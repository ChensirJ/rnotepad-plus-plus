"""Capture the real egui framebuffer and compare it with a platform baseline.

The editor renders with different system fonts and window chrome on each OS, so
each platform keeps its own committed baseline. The capture is produced inside
the running GUI by `RNP_GUI_SCREENSHOT` (egui `ViewportCommand::Screenshot`),
which makes it independent of screen-capture permissions and desktop
compositors and works on Windows, macOS and Xvfb alike.
"""
import argparse
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile
import time
import zlib


def read_png(path):
    """Decode an 8-bit RGBA non-interlaced PNG written by `write_screenshot_png`."""
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"not a PNG file: {path}")
    offset = 8
    width = height = None
    idat = bytearray()
    while offset < len(data):
        (length,) = struct.unpack(">I", data[offset:offset + 4])
        kind = data[offset + 4:offset + 8]
        chunk = data[offset + 8:offset + 8 + length]
        offset += 12 + length
        if kind == b"IHDR":
            width, height, depth, color, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
            if depth != 8 or color != 6 or interlace != 0:
                raise ValueError(
                    f"unsupported PNG format depth={depth} color={color} interlace={interlace}")
        elif kind == b"IDAT":
            idat.extend(chunk)
        elif kind == b"IEND":
            break
    if not width or not height:
        raise ValueError("PNG has no IHDR")
    raw = zlib.decompress(bytes(idat))
    stride = width * 4
    pixels = bytearray(height * stride)
    previous = bytearray(stride)
    position = 0
    for y in range(height):
        filter_type = raw[position]
        position += 1
        row = bytearray(raw[position:position + stride])
        position += stride
        if filter_type == 1:  # Sub
            for i in range(4, stride):
                row[i] = (row[i] + row[i - 4]) & 0xFF
        elif filter_type == 2:  # Up
            for i in range(stride):
                row[i] = (row[i] + previous[i]) & 0xFF
        elif filter_type == 3:  # Average
            for i in range(stride):
                left = row[i - 4] if i >= 4 else 0
                row[i] = (row[i] + ((left + previous[i]) >> 1)) & 0xFF
        elif filter_type == 4:  # Paeth
            for i in range(stride):
                a = row[i - 4] if i >= 4 else 0
                b = previous[i]
                c = previous[i - 4] if i >= 4 else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                predictor = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                row[i] = (row[i] + predictor) & 0xFF
        elif filter_type != 0:
            raise ValueError(f"unsupported PNG filter {filter_type}")
        pixels[y * stride:(y + 1) * stride] = row
        previous = row
    return width, height, bytes(pixels)


def run_capture(binary, theme, file, timeout):
    with tempfile.TemporaryDirectory(prefix="rnp-shot-") as directory:
        target = Path(directory) / f"{theme}.png"
        env = dict(os.environ)
        env.update({
            "RNP_GUI_SCREENSHOT": str(target),
            "RNP_GUI_THEME": theme,
            "RNP_GUI_TEST_LOCATORS": "1",
        })
        command = [str(binary), "--gui", str(file)]
        if sys.platform.startswith("linux"):
            env["LIBGL_ALWAYS_SOFTWARE"] = "1"
            command = ["xvfb-run", "-a", "-s", "-screen 0 1280x800x24 -dpi 96"] + command
        process = subprocess.run(command, env=env, capture_output=True, text=True,
                                 timeout=timeout)
        log = process.stdout + process.stderr
        if "RNP_GUI_SCREENSHOT_SAVED" not in log:
            raise AssertionError(
                f"GUI did not save a {theme} screenshot (exit {process.returncode}):\n{log}")
        if not target.is_file():
            raise AssertionError(f"Screenshot missing: {target}")
        width, height, pixels = read_png(target)
        return width, height, pixels, log


def summarize(width, height, pixels):
    """Reduce a framebuffer to a deterministic sample grid plus region colors."""
    grid_x, grid_y = 48, 30
    samples = []
    for gy in range(grid_y):
        y = min(height - 1, (gy * height) // grid_y)
        for gx in range(grid_x):
            x = min(width - 1, (gx * width) // grid_x)
            index = (y * width + x) * 4
            samples.append(list(pixels[index:index + 4]))
    # Region probes: menu/toolbar band, tab band, editor body, status bar.
    def average(x0, y0, x1, y1):
        total = [0, 0, 0, 0]
        count = 0
        for y in range(max(0, y0), min(height, y1), max(1, (y1 - y0) // 8)):
            for x in range(max(0, x0), min(width, x1), max(1, (x1 - x0) // 16)):
                index = (y * width + x) * 4
                for channel in range(4):
                    total[channel] += pixels[index + channel]
                count += 1
        return [round(value / max(count, 1), 2) for value in total]

    regions = {
        "toolbar": average(0, 0, width, int(height * 0.12)),
        "editor": average(int(width * 0.45), int(height * 0.35), width, int(height * 0.85)),
        "status": average(0, int(height * 0.94), width, height),
    }
    return {"width": width, "height": height,
            "grid": [grid_x, grid_y], "samples": samples, "regions": regions}


def compare(baseline, current, max_mean_diff, max_sample_fraction):
    # The sample grid and region probes are normalized to the window size, so a
    # few pixels of platform chrome variance (for example a 2px menu-bar height
    # difference between runner images) do not invalidate the baseline.
    if (abs(baseline["width"] - current["width"]) > 8
            or abs(baseline["height"] - current["height"]) > 16):
        raise AssertionError(
            f"Window size changed: {baseline['width']}x{baseline['height']} -> "
            f"{current['width']}x{current['height']}")
    differences = []
    changed = 0
    for old, new in zip(baseline["samples"], current["samples"]):
        delta = sum(abs(a - b) for a, b in zip(old, new)) / 4.0
        differences.append(delta)
        if delta > 8:
            changed += 1
    mean_diff = sum(differences) / len(differences)
    fraction = changed / len(differences)
    if mean_diff > max_mean_diff:
        raise AssertionError(
            f"Theme mean channel difference {mean_diff:.3f} exceeds {max_mean_diff}")
    if fraction > max_sample_fraction:
        raise AssertionError(
            f"Theme changed-sample fraction {fraction:.3f} exceeds {max_sample_fraction}")
    for region, old in baseline["regions"].items():
        new = current["regions"][region]
        delta = sum(abs(a - b) for a, b in zip(old, new)) / 4.0
        if delta > 24:
            raise AssertionError(
                f"Theme region {region} color moved {old} -> {new} (delta {delta:.1f})")
    return mean_diff, fraction


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--theme", choices=("dark", "light"), default="dark")
    parser.add_argument("--platform", default=None)
    parser.add_argument("--baseline-dir", type=Path,
                        default=Path(__file__).with_name("gui-baselines"))
    parser.add_argument("--update", action="store_true")
    parser.add_argument("--update-if-missing", action="store_true",
                        help="write a baseline artifact when none is committed yet")
    parser.add_argument("--artifact-dir", type=Path, default=None,
                        help="copy the captured baseline JSON here for upload")
    parser.add_argument("--max-mean-diff", type=float, default=2.0)
    parser.add_argument("--max-sample-fraction", type=float, default=0.04)
    parser.add_argument("--timeout", type=float, default=60.0)
    parser.add_argument("--verify-locators", action="store_true",
                        help="also assert the automation locator log is intact")
    args = parser.parse_args()

    platform = args.platform or {
        "win32": "Windows", "darwin": "macOS"}.get(sys.platform, "Linux")
    work = Path(tempfile.mkdtemp(prefix="rnp-shot-src-"))
    source = work / "sample.rs"
    source.write_text(
        "// screenshot baseline fixture\n"
        "fn main() {\n"
        "    let message = \"rnotepad++\";\n"
        "    println!(\"{message}\");\n"
        "}\n", encoding="utf-8")
    width, height, pixels, log = run_capture(args.binary, args.theme, source, args.timeout)
    if args.verify_locators:
        for marker in ("RNP_GUI_LOCATORS", "RNP_GUI_EDITOR"):
            if marker not in log:
                raise AssertionError(f"Missing automation locator {marker} in GUI log:\n{log}")
    summary = summarize(width, height, pixels)
    sized_path = args.baseline_dir / f"{platform}-{args.theme}-{width}x{height}.json"
    legacy_path = args.baseline_dir / f"{platform}-{args.theme}.json"
    baseline_path = None
    # Prefer an exact-size baseline, then the unsized platform/theme file, then
    # the nearest committed size for this platform/theme (normalized sampling).
    candidates = [p for p in (sized_path, legacy_path) if p.is_file()]
    others = sorted(args.baseline_dir.glob(f"{platform}-{args.theme}-*x*.json"))
    nearest = None
    nearest_distance = None
    for candidate in others:
        if candidate in candidates:
            continue
        try:
            previous = json.loads(candidate.read_text(encoding="utf-8"))
        except Exception:
            continue
        distance = abs(previous["width"] - width) + abs(previous["height"] - height)
        if nearest_distance is None or distance < nearest_distance:
            nearest, nearest_distance = candidate, distance
    if nearest is not None and nearest_distance <= 24:
        candidates.append(nearest)
    for candidate in candidates:
        previous = json.loads(candidate.read_text(encoding="utf-8"))
        if abs(previous["width"] - width) <= 8 and abs(previous["height"] - height) <= 16:
            baseline_path = candidate
            break
    if args.update_if_missing and baseline_path is None:
        # First capture for this platform/theme/size: prove the capture is
        # deterministic by running it a second time, then publish the baseline
        # as an artifact (and copy it to the artifact directory for upload).
        width2, height2, pixels2, _ = run_capture(
            args.binary, args.theme, source, args.timeout)
        second = summarize(width2, height2, pixels2)
        compare(summary, second, 0.0, 0.0)
        if args.artifact_dir:
            args.artifact_dir.mkdir(parents=True, exist_ok=True)
            (args.artifact_dir / sized_path.name).write_text(
                json.dumps(summary, sort_keys=True) + "\n", encoding="utf-8")
        print(f"GUI screenshot determinism verified for {platform}/{args.theme}; "
              f"publish baseline artifact {sized_path.name} ({width}x{height})")
        return
    if args.artifact_dir and baseline_path is not None:
        args.artifact_dir.mkdir(parents=True, exist_ok=True)
        (args.artifact_dir / sized_path.name).write_text(
            json.dumps(summary, sort_keys=True) + "\n", encoding="utf-8")
    if args.update:
        sized_path.parent.mkdir(parents=True, exist_ok=True)
        sized_path.write_text(json.dumps(summary, sort_keys=True) + "\n", encoding="utf-8")
        print(f"GUI screenshot baseline written: {sized_path} "
              f"({width}x{height}, regions={summary['regions']})")
        return
    if baseline_path is None:
        raise SystemExit(
            f"Missing GUI baseline for {platform}/{args.theme} {width}x{height}; run with --update")
    baseline = json.loads(baseline_path.read_text(encoding="utf-8"))
    mean_diff, fraction = compare(baseline, summary, args.max_mean_diff, args.max_sample_fraction)
    print(f"{platform} GUI {args.theme} screenshot matches baseline "
          f"({width}x{height}, mean_diff={mean_diff:.3f}, changed_fraction={fraction:.4f}, "
          f"regions={summary['regions']})")


if __name__ == "__main__":
    main()
