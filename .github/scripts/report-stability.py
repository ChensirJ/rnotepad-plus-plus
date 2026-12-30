"""Run the soak binary and write a comparable peak-memory and consistency report."""
import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import tempfile


def validate_report(result, seconds):
    """Reject incomplete measurements before publishing a successful report."""
    if result["schema"] != 1 or result["requested_seconds"] != seconds:
        raise ValueError("Unexpected soak report schema or requested duration")
    if not result["elapsed_seconds"] >= seconds or result["cycles"] <= 0:
        raise ValueError("Soak did not complete the requested duration and workload")
    cycles = result["cycles"]
    checks_per_cycle = result.get("checks_per_cycle", 6)
    if (not isinstance(checks_per_cycle, int) or checks_per_cycle < 6
            or result["consistency_checks"] != cycles * checks_per_cycle
            or result["peak_rss_bytes"] <= 0):
        raise ValueError("Incomplete consistency checks or missing peak memory")
    multipliers = {"index_read": 1, "replace_all": 1, "undo": 2, "redo": 1}
    for optional in ("macro_replay", "bookmark_step", "fold_toggle",
                     "encoding_decode", "encoding_encode", "plugin_call",
                     "find_cycle", "tab_cycle"):
        if optional in result["latency"]:
            multipliers[optional] = 1
    for operation, multiplier in multipliers.items():
        latency = result["latency"][operation]
        if latency["samples"] != cycles * multiplier:
            raise ValueError(f"Incomplete latency samples for {operation}")
        if not (0 < latency["p50_upper_ns"] <= latency["p95_upper_ns"]
                <= latency["p99_upper_ns"] <= latency["max_ns"]):
            raise ValueError(f"Invalid latency bounds for {operation}")


def validate_budgets(result, max_replace_p95_ms=None, max_peak_memory_mb=None):
    if max_replace_p95_ms is not None:
        actual = result["latency"]["replace_all"]["p95_upper_ns"] / 1_000_000
        if actual > max_replace_p95_ms:
            raise ValueError(f"replace_all p95 {actual:.4f} ms exceeds budget {max_replace_p95_ms:.4f} ms")
    if max_peak_memory_mb is not None:
        actual = result["peak_rss_bytes"] / (1024 * 1024)
        if actual > max_peak_memory_mb:
            raise ValueError(f"peak memory {actual:.2f} MiB exceeds budget {max_peak_memory_mb:.2f} MiB")


def validate_trend(result, baseline, max_regression_percent):
    """Compare like-for-like: the latency baseline stores the per-bucket upper
    bound (replace_p95_ns); the report stores the shared bucketed p95 plus the
    exact maximum. Compare both against their matching baseline entries."""
    current = {
        "replace_p95_ns": result["latency"]["replace_all"]["p95_upper_ns"],
        "replace_max_ns": result["latency"]["replace_all"]["max_ns"],
        "peak_rss_bytes": result["peak_rss_bytes"],
    }
    for metric, value in current.items():
        reference = baseline.get(metric)
        if reference is None:
            continue
        if not isinstance(reference, (int, float)) or reference <= 0:
            raise ValueError(f"Baseline is missing a positive {metric}")
        increase = (value - reference) / reference * 100
        if increase > max_regression_percent:
            raise ValueError(f"{metric} regressed {increase:.2f}% over baseline; budget is {max_regression_percent:.2f}%")


def report_summary(result, name):
    lines = [
        f"### Stability sample: {name}",
        "",
        f"- Platform: `{result['platform']}`; commit: `{result['commit']}`",
        f"- Elapsed: {result['elapsed_seconds']:.3f} s; cycles: {result['cycles']:,}; "
        f"consistency checks: {result['consistency_checks']:,}",
        f"- Peak memory: {result['peak_rss_bytes']:,} bytes (`{result['peak_memory_metric']}`)",
        "",
        "| Operation | Samples | p50 upper (ms) | p95 upper (ms) | p99 upper (ms) | Max (ms) |",
        "| --- | ---: | ---: | ---: | ---: | ---: |",
    ]
    for operation, latency in result["latency"].items():
        timings = " | ".join(f"{latency[key] / 1_000_000:.4f}"
                             for key in ("p50_upper_ns", "p95_upper_ns", "p99_upper_ns", "max_ns"))
        lines.append(f"| `{operation}` | {latency['samples']:,} | {timings} |")
    return "\n".join(lines) + "\n\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("seconds", type=int)
    parser.add_argument("report", type=Path)
    parser.add_argument("--max-replace-p95-ms", type=float)
    parser.add_argument("--max-peak-memory-mb", type=float)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--max-regression-percent", type=float, default=25.0)
    args = parser.parse_args()
    if args.seconds < 1:
        parser.error("seconds must be positive")
    system = platform.system()
    if system == "Linux":
        timer = ["/usr/bin/time", "-f", "peak_rss_kib=%M"]
        peak_pattern, multiplier = r"^peak_rss_kib=(\d+)$", 1024
        memory_metric = "gnu_time_peak_rss"
    elif system == "Darwin":
        timer = ["/usr/bin/time", "-l"]
        peak_pattern, multiplier = r"^\s*(\d+)\s+maximum resident set size$", 1
        memory_metric = "bsd_time_peak_rss"
    elif system == "Windows":
        timer = []
        peak_pattern, multiplier = r"^peak_working_set_bytes=(\d+)$", 1
        memory_metric = "win32_peak_working_set"
    else:
        parser.error(f"peak RSS measurement is not configured for {system}")

    args.report.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="rnp-soak-") as directory:
        started = datetime.now(timezone.utc).isoformat()
        run = subprocess.run(timer + [str(args.binary.resolve(strict=True)), str(args.seconds),
                                     str(Path(directory) / "indexed.txt")],
                             capture_output=True, text=True, timeout=args.seconds + 60)
        args.report.with_suffix(".stderr.log").write_text(run.stderr, encoding="utf-8")
        if run.returncode:
            raise SystemExit(f"Soak failed ({run.returncode}):\n{run.stderr}")
    peak = re.search(peak_pattern, run.stderr, re.MULTILINE)
    if not peak or int(peak[1]) == 0:
        raise SystemExit("Missing or zero peak RSS measurement")
    result = json.loads(run.stdout)
    result.update(
        peak_rss_bytes=int(peak[1]) * multiplier,
        peak_memory_metric=memory_metric,
        started_utc=started,
        platform=f"{system}/{platform.machine()}",
        commit=subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
        rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
    )
    validate_report(result, args.seconds)
    validate_budgets(result, args.max_replace_p95_ms, args.max_peak_memory_mb)
    if args.baseline:
        validate_trend(result, json.loads(args.baseline.read_text(encoding="utf-8")), args.max_regression_percent)
    args.report.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with Path(summary).open("a", encoding="utf-8") as output:
            output.write(report_summary(result, args.report.name))
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
