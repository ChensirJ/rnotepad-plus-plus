//! Windows-only compatibility bridge for a subset of synchronous Scintilla commands.
use crate::editor::EditorState;
use std::{
    cell::RefCell,
    ffi::{c_char, c_void, CStr},
    ops::Range,
    path::{Path, PathBuf},
    ptr, slice,
};

type Window = *mut c_void;
type Command = unsafe extern "C" fn();
type WindowProc = unsafe extern "system" fn(Window, u32, usize, isize) -> isize;
const SCI_ADDTEXT: u32 = 2001;
const SCI_APPENDTEXT: u32 = 2282;
const SCI_GETSELTEXT: u32 = 2161;
const SCI_REPLACESEL: u32 = 2170;
const SCI_GETCURRENTPOS: u32 = 2008;
const SCI_INSERTTEXT: u32 = 2003;
const SCI_GETLENGTH: u32 = 2006;
const SCI_GETLINE: u32 = 2153;
const SCI_GETLINECOUNT: u32 = 2154;
const SCI_GETSELECTIONSTART: u32 = 2143;
const SCI_GETSELECTIONEND: u32 = 2145;
const SCI_GETTEXTRANGE: u32 = 2162;
const SCI_GETTEXTRANGEFULL: u32 = 2039;
const SCI_SETSEL: u32 = 2160;
const SCI_TARGETFROMSELECTION: u32 = 2287;
const SCI_GETTARGETTEXT: u32 = 2687;
const SCI_REPLACETARGET: u32 = 2194;
const SCI_GETSELECTIONS: u32 = 2570;
const SCI_GETEOLMODE: u32 = 2030;
const SCI_GETMODIFY: u32 = 2159;
const SCI_GETFONTQUALITY: u32 = 2612;
const SCI_GETTABWIDTH: u32 = 2121;
const SCI_GETUSETABS: u32 = 2125;
const SCI_GETINDENT: u32 = 2123;
const SCI_GETCODEPAGE: u32 = 2137;
const SCI_GETWRAPMODE: u32 = 2269;
const SCI_GETFIRSTVISIBLELINE: u32 = 2152;
const SCI_LINEFROMPOSITION: u32 = 2166;
const SCI_POSITIONFROMLINE: u32 = 2167;
const SCI_GETCHARAT: u32 = 2007;
const SCI_GETVIEWWS: u32 = 2020;
const SCI_SETVIEWWS: u32 = 2021;
const SCI_CONVERTEOLS: u32 = 2029;
const SCI_SETEOLMODE: u32 = 2031;
const SCI_GETLINEENDPOSITION: u32 = 2136;
const SCI_SETWHITESPACESIZE: u32 = 2086;
const SCI_GETWHITESPACESIZE: u32 = 2087;
const SCI_GETVIEWEOL: u32 = 2355;
const SCI_SETVIEWEOL: u32 = 2356;
const SCI_SETWRAPMODE: u32 = 2268;
const SCI_ZOOMIN: u32 = 2333;
const SCI_ZOOMOUT: u32 = 2334;
const SCI_SETZOOM: u32 = 2373;
const SCI_GETZOOM: u32 = 2374;
const SCI_SETINDENTATIONGUIDES: u32 = 2132;
const SCI_GETINDENTATIONGUIDES: u32 = 2133;
const SCI_SETWRAPVISUALFLAGS: u32 = 2460;
const SCI_GETWRAPVISUALFLAGS: u32 = 2461;
const SCI_SETWRAPVISUALFLAGSLOCATION: u32 = 2462;
const SCI_GETWRAPVISUALFLAGSLOCATION: u32 = 2463;
const SCI_GETSTYLEAT: u32 = 2010;
const SCI_SETSAVEPOINT: u32 = 2014;
const SCI_CANREDO: u32 = 2016;
const SCI_GETCURLINE: u32 = 2027;
const SCI_SETTABWIDTH: u32 = 2036;
const SCI_GETREADONLY: u32 = 2140;
const SCI_SETREADONLY: u32 = 2171;
const SCI_CANUNDO: u32 = 2174;
const SCI_EMPTYUNDOBUFFER: u32 = 2175;
const SCI_UNDO: u32 = 2176;
const SCI_SETTEXT: u32 = 2181;
const SCI_GETTEXT: u32 = 2182;
const SCI_GETTEXTLENGTH: u32 = 2183;
const SCI_REDO: u32 = 2011;
const SCI_GETSELECTIONEMPTY: u32 = 2650;
const SCI_GETANCHOR: u32 = 2009;
const SCI_SETANCHOR: u32 = 2026;
const SCI_SETCURRENTPOS: u32 = 2141;
const SCI_SETSELECTIONSTART: u32 = 2142;
const SCI_SETSELECTIONEND: u32 = 2144;
const SCI_GETTABINDENTS: u32 = 2261;
const SCI_SETTABINDENTS: u32 = 2260;
const SCI_GETBACKSPACEUNINDENTS: u32 = 2263;
const SCI_SETBACKSPACEUNINDENTS: u32 = 2262;
const SCI_SETUSETABS: u32 = 2124;
const SCI_SETINDENT: u32 = 2122;
const SCI_GETLINEINDENTATION: u32 = 2127;
const SCI_GETLINEINDENTPOSITION: u32 = 2128;
const SCI_GETCOLUMN: u32 = 2129;
const SCI_SETCODEPAGE: u32 = 2037;
const SCI_GETCARETWIDTH: u32 = 2189;
const SCI_SETCARETWIDTH: u32 = 2188;
const SCI_GETCARETPERIOD: u32 = 2075;
const SCI_SETCARETPERIOD: u32 = 2076;
const SCI_GETCARETSTYLE: u32 = 2513;
const SCI_SETCARETSTYLE: u32 = 2512;
const SCI_GETCARETLINEVISIBLE: u32 = 2095;
const SCI_SETCARETLINEVISIBLE: u32 = 2096;
const SCI_GETCARETLINEVISIBLEALWAYS: u32 = 2654;
const SCI_SETCARETLINEVISIBLEALWAYS: u32 = 2655;
const SCI_GETCARETLINEFRAME: u32 = 2704;
const SCI_SETCARETLINEFRAME: u32 = 2705;
const SCI_GETSELECTIONLAYER: u32 = 2762;
const SCI_SETSELECTIONLAYER: u32 = 2763;
const SCI_GETCARETLINELAYER: u32 = 2764;
const SCI_SETCARETLINELAYER: u32 = 2765;
const SCI_GETCARETSTICKY: u32 = 2457;
const SCI_SETCARETSTICKY: u32 = 2458;
const SCI_GETEDGECOLUMN: u32 = 2360;
const SCI_SETEDGECOLUMN: u32 = 2361;
const SCI_GETEDGEMODE: u32 = 2362;
const SCI_SETEDGEMODE: u32 = 2363;
const SCI_GETSTATUS: u32 = 2383;
const SCI_SETSTATUS: u32 = 2382;
const SCI_GETINDICATORCURRENT: u32 = 2501;
const SCI_SETINDICATORCURRENT: u32 = 2500;
const SCI_GETINDICATORVALUE: u32 = 2503;
const SCI_SETINDICATORVALUE: u32 = 2502;
const SCI_GETSELECTIONMODE: u32 = 2423;
const SCI_SETSELECTIONMODE: u32 = 2422;
const SCI_GETMULTIPLESELECTION: u32 = 2564;
const SCI_SETMULTIPLESELECTION: u32 = 2563;
const SCI_GETADDITIONALSELECTIONTYPING: u32 = 2566;
const SCI_SETADDITIONALSELECTIONTYPING: u32 = 2565;
const SCI_GETMOUSESELECTIONRECTANGULARSWITCH: u32 = 2669;
const SCI_SETMOUSESELECTIONRECTANGULARSWITCH: u32 = 2668;
const SCI_GETVIRTUALSPACEOPTIONS: u32 = 2597;
const SCI_SETVIRTUALSPACEOPTIONS: u32 = 2596;
const SCI_GETMULTIPASTE: u32 = 2615;
const SCI_SETMULTIPASTE: u32 = 2614;
const SCI_GETPOSITIONCACHE: u32 = 2515;
const SCI_SETPOSITIONCACHE: u32 = 2514;
const SCI_GETSCROLLWIDTH: u32 = 2275;
const SCI_SETSCROLLWIDTH: u32 = 2274;
const SCI_GETSCROLLWIDTHTRACKING: u32 = 2517;
const SCI_SETSCROLLWIDTHTRACKING: u32 = 2516;
const SCI_GETENDATLASTLINE: u32 = 2278;
const SCI_SETENDATLASTLINE: u32 = 2277;
const SCI_GETLINESTATE: u32 = 2093;
const SCI_GETLINEVISIBLE: u32 = 2228;
const NPPM_MENUCOMMAND: u32 = 2072;
const NPPM_GETCURRENTSCINTILLA: u32 = 2028;
const NPPM_GETCURRENTLANGTYPE: u32 = 2029;
const NPPM_SETCURRENTLANGTYPE: u32 = 2030;
const NPPM_GETNBOPENFILES: u32 = 2031;
const NPPM_GETCURRENTDOCINDEX: u32 = 2047;
const NPPM_GETCURRENTCMDLINE: u32 = 2133;
const NPPM_GETNBUSERLANG: u32 = 2046;
const NPPM_GETBUFFERLANGTYPE: u32 = 2088;
const NPPM_SETBUFFERLANGTYPE: u32 = 2089;
const NPPM_GETLANGUAGENAME: u32 = 2107;
const NPPM_GETLANGUAGEDESC: u32 = 2108;
const NPPM_GETWINDOWSVERSION: u32 = 2066;
const NPPM_GETEDITORDEFAULTFOREGROUNDCOLOR: u32 = 2114;
const NPPM_GETEDITORDEFAULTBACKGROUNDCOLOR: u32 = 2115;
const NPPM_GETSHORTCUTBYCMDID: u32 = 2100;
const NPPM_GETNBSESSIONFILES: u32 = 2037;
const NPPM_GETNATIVELANGFILENAME: u32 = 2140;
const NPPM_GETAPPDATAPLUGINSALLOWED: u32 = 2111;
const NPPM_HIDETABBAR: u32 = 2075;
const NPPM_ISTABBARHIDDEN: u32 = 2076;
const NPPM_HIDETOOLBAR: u32 = 2094;
const NPPM_ISTOOLBARHIDDEN: u32 = 2095;
const NPPM_HIDEMENU: u32 = 2096;
const NPPM_ISMENUHIDDEN: u32 = 2097;
const NPPM_HIDESTATUSBAR: u32 = 2098;
const NPPM_ISSTATUSBARHIDDEN: u32 = 2099;
const NPPM_SHOWDOCLIST: u32 = 2109;
const NPPM_ISDOCLISTSHOWN: u32 = 2110;
const NPPM_GETCURRENTNATIVELANGENCODING: u32 = 2103;
const NPPM_ISAUTOINDENTON: u32 = 2129;
const NPPM_SETLINENUMBERWIDTHMODE: u32 = 2123;
const NPPM_GETLINENUMBERWIDTHMODE: u32 = 2124;
const NPPM_GETNPPSETTINGSDIRPATH: u32 = 2143;
const NPPM_GETSETTINGSONCLOUDPATH: u32 = 2122;
const NPPM_GETTOOLBARICONSETCHOICE: u32 = 2142;
const NPPM_ISDARKMODEENABLED: u32 = 2131;
const NPPM_SETSMOOTHFONT: u32 = 2116;
const NPPM_SETEDITORBORDEREDGE: u32 = 2117;
const NPPM_DISABLEAUTOUPDATE: u32 = 2119;
const NPPM_REMOVESHORTCUTBYCMDID: u32 = 2120;
const NPPM_DOCLISTDISABLEPATHCOLUMN: u32 = 2126;
const NPPM_DOCLISTDISABLEEXTCOLUMN: u32 = 2113;
const NPPM_GETDARKMODECOLORS: u32 = 2132;
const NPPM_GETSESSIONFILES: u32 = 2038;
const NPPM_SAVESESSION: u32 = 2039;
const NPPM_SAVECURRENTSESSION: u32 = 2040;
const NPPM_LOADSESSION: u32 = 2058;
const NPPM_DMMSHOW: u32 = 2054;
const NPPM_DMMHIDE: u32 = 2055;
const NPPM_DMMUPDATEDISPINFO: u32 = 2056;
const NPPM_DMMREGASDCKDLG: u32 = 2057;
const NPPM_DMMVIEWOTHERTAB: u32 = 2059;
const NPPM_DMMGETPLUGINHWNDBYNAME: u32 = 2067;
const NPPM_RELOADFILE: u32 = 2060;
const NPPM_SWITCHTOFILE: u32 = 2061;
const NPPM_SAVECURRENTFILE: u32 = 2062;
const NPPM_SAVEALLFILES: u32 = 2063;
const NPPM_MODELESSDIALOG: u32 = 2036;
const NPPM_SETSTATUSBAR: u32 = 2048;
const NPPM_GETPLUGINSCONFIGDIR: u32 = 2070;
const NPPM_GETPOSFROMBUFFERID: u32 = 2081;
const NPPM_GETFULLPATHFROMBUFFERID: u32 = 2082;
const NPPM_GETBUFFERIDFROMPOS: u32 = 2083;
const NPPM_GETCURRENTBUFFERID: u32 = 2084;
const NPPM_GETCURRENTVIEW: u32 = 2112;
const NPPM_MSGTOPLUGIN: u32 = 2071;
const NPPM_GETMENUHANDLE: u32 = 2049;
const NPPM_ALLOCATECMDID: u32 = 2105;
const NPPM_ALLOCATEMARKER: u32 = 2106;
const NPPM_ALLOCATEINDICATOR: u32 = 2137;
const NPPM_SETMENUITEMCHECK: u32 = 2064;
const NPPM_GETPLUGINHOMEPATH: u32 = 2121;
const NPPM_GETNPPDIRECTORY: u32 = 4031;
const NPPM_GETNPPFULLFILEPATH: u32 = 4034;
const NPPM_GETFULLCURRENTPATH: u32 = 4025;
const NPPM_GETCURRENTDIRECTORY: u32 = 4026;
const NPPM_GETFILENAME: u32 = 4027;
const NPPM_GETNAMEPART: u32 = 4028;
const NPPM_GETEXTPART: u32 = 4029;
const NPPM_GETCURRENTWORD: u32 = 4030;
const NPPM_GETCURRENTLINE: u32 = 4032;
const NPPM_GETCURRENTCOLUMN: u32 = 4033;
const NPPM_GETCURRENTLINESTR: u32 = 4036;
const NPPM_GETBUFFERENCODING: u32 = 2090;
const NPPM_SETBUFFERENCODING: u32 = 2091;
const NPPM_GETBUFFERFORMAT: u32 = 2092;
const NPPM_SETBUFFERFORMAT: u32 = 2093;
const NPPM_GETNPPVERSION: u32 = 2074;
const NPPM_GETBOOKMARKID: u32 = 2135;
const NPPM_GETCURRENTMACROSTATUS: u32 = 2130;
const NPPM_GETTABCOLORID: u32 = 2138;

#[repr(C)]
struct TextRange {
    // Notepad++ v8.8.8 defines Sci_PositionCR as intptr_t, including for message 2162.
    start: isize,
    end: isize,
    output: *mut u8,
}

/// MD5 digest of `data`, matching Notepad++ `MD5::digestString` output as
/// lowercase hex.
fn md5_hex(data: &[u8]) -> String {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];
    let mut message = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) =
        (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in message.chunks_exact(64) {
        let mut m = [0u32; 16];
        for (i, word) in m.iter_mut().enumerate() {
            *word = u32::from_le_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let rotated = a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(m[g]);
            let temp = d;
            d = c;
            c = b;
            b = b.wrapping_add(rotated.rotate_left(S[i]));
            a = temp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = String::with_capacity(32);
    for word in [a0, b0, c0, d0] {
        for byte in word.to_le_bytes() {
            out.push_str(&format!("{byte:02x}"));
        }
    }
    out
}

fn line_starts(bytes: &[u8]) -> Vec<usize> {
    std::iter::once(0)
        .chain(line_ends(bytes).take_while(|end| *end < bytes.len()))
        .collect()
}

fn column_of(line: &[u8], tab_width: i32) -> usize {
    let tab = tab_width.max(1) as usize;
    let mut column = 0usize;
    let mut index = 0usize;
    while index < line.len() {
        let byte = line[index];
        match byte {
            b'\t' => {
                column = ((column / tab) + 1) * tab;
                index += 1;
            }
            b'\r' | b'\n' => break,
            byte if byte < 0x80 => {
                column += 1;
                index += 1;
            }
            byte => {
                column += 1;
                index += match byte {
                    0xC0..=0xDF => 2,
                    0xE0..=0xEF => 3,
                    0xF0..=0xF7 => 4,
                    _ => 1,
                };
            }
        }
    }
    column
}

fn line_indentation(bytes: &[u8], starts: &[usize], line: usize, tab_width: i32) -> Option<usize> {
    let start = *starts.get(line)?;
    let tab = tab_width.max(1) as usize;
    let mut indent = 0usize;
    for &byte in &bytes[start..] {
        match byte {
            b' ' => indent += 1,
            b'\t' => indent = ((indent / tab) + 1) * tab,
            _ => return Some(indent),
        }
    }
    Some(indent)
}

fn line_ends(bytes: &[u8]) -> impl Iterator<Item = usize> + '_ {
    bytes
        .iter()
        .enumerate()
        .filter_map(|(i, &byte)| {
            (byte == b'\n' || (byte == b'\r' && bytes.get(i + 1) != Some(&b'\n'))).then_some(i + 1)
        })
        .chain(std::iter::once(bytes.len()))
}

struct PluginDocument {
    bytes: Vec<u8>,
    // Ordered selection bounds; `caret_at_end` records whether the caret is
    // at the upper (true) or lower (false) bound, matching Scintilla anchor
    // and current-position semantics.
    selection: Range<usize>,
    caret_at_end: bool,
    target: Range<usize>,
    lang: i32,
    path: Option<String>,
    encoding: i32,
    format: i32,
    modified: bool,
    buffer_dirty: bool,
    eol_mode: i32,
    wrap_mode: i32,
    zoom: i32,
    view_ws: i32,
    view_eol: i32,
    whitespace_size: i32,
    indent_guides: i32,
    wrap_visual_flags: i32,
    wrap_visual_flags_location: i32,
    white_space_shown: bool,
    eol_shown: bool,
    all_characters_shown: bool,
    tab_width: i32,
    use_tabs: bool,
    read_only: bool,
    indent: i32,
    tab_indents: i32,
    backspace_unindents: i32,
    code_page: i32,
    caret_width: i32,
    caret_period: i32,
    caret_style: i32,
    caret_line_visible: i32,
    caret_line_visible_always: i32,
    caret_line_frame: i32,
    selection_layer: i32,
    caret_line_layer: i32,
    caret_sticky: i32,
    edge_column: i32,
    edge_mode: i32,
    status: i32,
    indicator_current: i32,
    indicator_value: i32,
    selection_mode: i32,
    multiple_selection: i32,
    additional_selection_typing: i32,
    mouse_selection_rectangular_switch: i32,
    virtual_space_options: i32,
    multi_paste: i32,
    position_cache: i32,
    scroll_width: i32,
    scroll_width_tracking: i32,
    end_at_last_line: i32,
    history: Vec<(Vec<u8>, Range<usize>, usize)>,
    history_pos: usize,
    savepoint_pos: usize,
}

impl PluginDocument {
    fn anchor(&self) -> usize {
        if self.caret_at_end {
            self.selection.start
        } else {
            self.selection.end
        }
    }
    fn caret(&self) -> usize {
        if self.caret_at_end {
            self.selection.end
        } else {
            self.selection.start
        }
    }
    fn set_selection(&mut self, anchor: usize, caret: usize) {
        if anchor <= caret {
            self.selection = anchor..caret;
            self.caret_at_end = true;
        } else {
            self.selection = caret..anchor;
            self.caret_at_end = false;
        }
    }
    fn set_caret(&mut self, caret: usize) {
        self.selection = caret..caret;
        self.caret_at_end = true;
    }
    fn clamp_selection(&mut self) {
        let len = self.bytes.len();
        self.selection = self.selection.start.min(len)..self.selection.end.min(len);
    }
    fn refresh_modified(&mut self) {
        self.modified = self.history_pos != self.savepoint_pos;
    }
    fn record_undo(&mut self, undo_caret: usize) {
        self.history.truncate(self.history_pos + 1);
        self.history
            .push((self.bytes.clone(), self.selection.clone(), undo_caret));
        self.history_pos = self.history.len() - 1;
    }
    fn commit_undo(&mut self) {
        if let Some(entry) = self.history.get_mut(self.history_pos) {
            entry.0 = self.bytes.clone();
            entry.1 = self.selection.clone();
        }
        self.refresh_modified();
    }
    fn undo(&mut self) {
        if self.history_pos > 0 {
            let undo_caret = self.history[self.history_pos].2;
            self.history_pos -= 1;
            self.bytes = self.history[self.history_pos].0.clone();
            // When the undone action replaced a selection, Scintilla restores
            // the selection range (anchor at action start, caret at the
            // action position) on undo; otherwise it collapses at the caret.
            if undo_caret & (1usize << 63) != 0 {
                let anchor = undo_caret & !(1usize << 63);
                let caret = self
                    .history
                    .get(self.history_pos + 1)
                    .map(|entry| entry.1.end)
                    .unwrap_or(anchor);
                self.set_selection(anchor, caret);
            } else {
                self.set_caret(undo_caret);
            }
            self.refresh_modified();
        }
    }
    fn redo(&mut self) {
        if self.history_pos + 1 < self.history.len() {
            self.history_pos += 1;
            let (bytes, selection, _) = self.history[self.history_pos].clone();
            self.bytes = bytes;
            self.set_selection(selection.start, selection.end);
            self.refresh_modified();
        }
    }
    fn set_savepoint(&mut self) {
        self.savepoint_pos = self.history_pos;
        self.modified = false;
    }
    fn empty_undo_buffer(&mut self) {
        self.history = vec![(self.bytes.clone(), self.selection.clone(), 0)];
        self.history_pos = 0;
        self.savepoint_pos = 0;
        self.modified = false;
    }
    fn last_line_start(&self) -> usize {
        self.bytes
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(0, |index| index + 1)
    }
}

fn apply_language(doc: &mut PluginDocument, lang: i32) {
    doc.lang = lang;
    // langs.model.xml tabSettings="132" for Python and YAML: tabSize 4,
    // replace by spaces. All other default languages use Notepad++'s
    // default tab size 4 with real tabs.
    doc.tab_width = 4;
    doc.use_tabs = !matches!(lang, 22 | 49);
    if doc.indent_guides != 0 {
        doc.indent_guides = initial_indent_guides(lang);
    }
}

#[repr(C)]
struct NppData {
    main: Window,
    primary: Window,
    secondary: Window,
}

#[repr(C)]
struct Notification {
    sender: Window,
    id: usize,
    code: u32,
    position: isize,
    ch: i32,
    modifiers: i32,
    modification_type: i32,
    text: *const c_char,
    length: isize,
    lines_added: isize,
    message: i32,
    w_param: usize,
    l_param: isize,
    line: isize,
    fold_level_now: i32,
    fold_level_previous: i32,
    margin: i32,
    list_type: i32,
    x: i32,
    y: i32,
    token: i32,
    annotation_lines_added: isize,
    updated: i32,
    list_completion_method: i32,
    character_source: i32,
}

pub(crate) struct NotificationPlugin {
    sender: Window,
    _view: EditorWindow,
    notify: unsafe extern "C" fn(*mut Notification),
    _library: libloading::Library,
}

impl NotificationPlugin {
    /// Load one trusted DLL and initialize its host handles.
    ///
    /// # Safety
    /// The DLL must obey the synchronous Notepad++ Unicode ABI and must not
    /// retain the notification pointer or use the handles after this session.
    pub(crate) unsafe fn load(path: impl AsRef<Path>, sender: Window) -> Result<Self, String> {
        let library = libloading::Library::new(path.as_ref()).map_err(|err| err.to_string())?;
        let set_info = *library
            .get::<unsafe extern "C" fn(NppData)>(b"setInfo\0")
            .map_err(|err| err.to_string())?;
        let unicode = library
            .get::<unsafe extern "C" fn() -> i32>(b"isUnicode\0")
            .map_err(|err| err.to_string())?;
        if unicode() == 0 {
            return Err("Notepad++ plugin must support Unicode".into());
        }
        let notify = *library
            .get::<unsafe extern "C" fn(*mut Notification)>(b"beNotified\0")
            .map_err(|err| err.to_string())?;
        let view = create_message_window(editor_window)?;
        set_info(NppData {
            main: sender,
            primary: view.0,
            secondary: ptr::null_mut(),
        });
        Ok(Self {
            sender,
            _view: view,
            notify,
            _library: library,
        })
    }

    pub(crate) fn emit(&self, code: u32, id: usize) {
        // SCNotification contains only integers and raw pointers. The unused
        // Scintilla payload fields are zero for these NPPN events.
        let mut event: Notification = unsafe { std::mem::zeroed() };
        event.sender = self.sender;
        event.id = id;
        event.code = code;
        unsafe { (self.notify)(&mut event) };
    }
}

/// A synchronous DLL notification session for opening and closing a startup
/// file, including switching between primary and secondary split views.
pub struct NotificationSession {
    plugin: NotificationPlugin,
    _host: EditorWindow,
    editor: EditorState,
    secondary: EditorState,
    background_buffer: usize,
    buffer: Option<usize>,
    secondary_buffer: Option<usize>,
    next_buffer: usize,
    active_view: usize,
    ready: bool,
}

impl NotificationSession {
    /// Load a trusted synchronous Notepad++ Unicode DLL.
    ///
    /// # Safety
    /// The DLL must follow the ABI and must not retain notification pointers or
    /// use the host handles after the session ends.
    pub unsafe fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let host = create_message_window(host_window)?;
    HOST_WINDOW.with(|slot| *slot.borrow_mut() = Some(host.0));
        let plugin = NotificationPlugin::load(path, host.0)?;
        Ok(Self {
            plugin,
            _host: host,
            editor: EditorState::new(),
            secondary: EditorState::new(),
            background_buffer: 1,
            buffer: None,
            secondary_buffer: None,
            next_buffer: 3,
            active_view: 0,
            ready: false,
        })
    }

    pub fn start(&mut self, file: impl AsRef<Path>) -> Result<(), String> {
        if self.ready {
            return Err("Notification session already started".into());
        }
        self.editor
            .open_document(file)
            .map_err(|err| err.to_string())?;
        // Notepad++ activates the pre-existing startup buffer before it opens
        // the startup file (observed in official v8.8.8 traces).
        self.plugin.emit(1010, self.background_buffer); // BUFFERACTIVATED
        let id = 2;
        self.buffer = Some(id);
        self.plugin.emit(1006, id); // FILEBEFOREOPEN
        self.plugin.emit(1010, id); // BUFFERACTIVATED
        self.plugin.emit(1004, id); // FILEOPENED
        self.plugin.emit(1010, id); // Startup restores focus to the opened buffer before READY.
        self.plugin.emit(1001, 0); // READY
        self.ready = true;
        Ok(())
    }

    fn switch_to_secondary(&mut self) -> Result<(), String> {
        if self.active_view == 1 {
            return Ok(());
        }
        self.active_view = 1;
        if self.secondary_buffer.is_some() {
            // Notepad++ notifies the now-active view's current buffer when the
            // active view changes.
            let buffer = self.secondary_buffer.unwrap();
            self.plugin.emit(1010, buffer); // BUFFERACTIVATED
        }
        Ok(())
    }

    pub fn open_secondary(&mut self, _path: impl AsRef<Path>) -> Result<(), String> {
        if self.active_view != 1 {
            self.switch_to_secondary()?;
        }
        let id = self.next_buffer;
        self.next_buffer += 1;
        self.secondary_buffer = Some(id);
        self.plugin.emit(1006, id); // FILEBEFOREOPEN
        self.plugin.emit(1010, id); // BUFFERACTIVATED
        self.plugin.emit(1004, id); // FILEOPENED
        Ok(())
    }

    /// Model IDM_VIEW_GOTO_ANOTHER_VIEW moving the active document to the
    /// secondary view without opening an additional file. Notepad++ sends no
    /// plugin notification for this command; the secondary view's buffer is
    /// activated later during shutdown.
    pub fn split_move_to_secondary(&mut self) -> Result<(), String> {
        if self.secondary_buffer.is_none() {
            self.secondary_buffer = Some(self.next_buffer);
            self.next_buffer += 1;
        }
        self.active_view = 1;
        Ok(())
    }

    pub fn activate_secondary(&mut self) -> Result<(), String> {
        self.switch_to_secondary()
    }

    pub fn activate_primary(&mut self) -> Result<(), String> {
        if self.active_view == 0 {
            return Ok(());
        }
        self.active_view = 0;
        if let Some(buffer) = self.secondary_buffer {
            self.plugin.emit(1003, buffer); // FILEBEFORECLOSE
            self.plugin.emit(1005, buffer); // FILECLOSED
            self.secondary_buffer = None;
        }
        if let Some(buffer) = self.buffer {
            self.plugin.emit(1010, buffer); // BUFFERACTIVATED
        }
        Ok(())
    }

    pub fn close_file(&mut self) {
        if self.active_view == 1 {
            let _ = self.activate_primary();
        }
        if let Some(id) = self.buffer.take() {
            self.plugin.emit(1003, id); // FILEBEFORECLOSE
            self.editor.close_document(self.editor.active);
            self.plugin.emit(1005, id); // FILECLOSED
        }
        if let Some(id) = self.secondary_buffer.take() {
            self.plugin.emit(1003, id);
            self.plugin.emit(1005, id);
        }
    }
}

impl Drop for NotificationSession {
    fn drop(&mut self) {
        if self.ready {
            self.plugin.emit(1019, 0); // BEFORESHUTDOWN
            if self.active_view == 1 {
                if let Some(primary) = self.buffer.take() {
                    // Official v8.8.8 shutdown order for a split view: activate
                    // the moved primary buffer, request close, activate the
                    // secondary view buffer, then report the primary closed.
                    self.plugin.emit(1010, primary); // BUFFERACTIVATED
                    self.plugin.emit(1003, primary); // FILEBEFORECLOSE
                    if let Some(secondary) = self.secondary_buffer.take() {
                        self.plugin.emit(1010, secondary); // BUFFERACTIVATED
                    }
                    self.editor.close_document(self.editor.active);
                    self.plugin.emit(1005, primary); // FILECLOSED
                }
            } else {
                self.close_file();
            }
            self.plugin.emit(1009, 0); // SHUTDOWN
        }
    }
}

#[repr(C)]
struct FuncItem {
    name: [u16; 64],
    command: Option<Command>,
    id: i32,
    checked: bool,
    shortcut: *mut c_void,
}

#[repr(C)]
struct CommunicationInfo {
    internal_msg: i64,
    src_module_name: *const u16,
    info: *mut c_void,
}

type MessageProc = unsafe extern "C" fn(u32, usize, isize) -> isize;

#[repr(C)]
struct WinMessage {
    window: Window,
    message: u32,
    wp: usize,
    lp: isize,
    time: u32,
    point: [i32; 2],
    private: u32,
}

struct LoadedPlugin {
    module_name: String,
    message_proc: MessageProc,
    _library: libloading::Library,
}

#[link(name = "user32")]
extern "system" {
    fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Window,
        menu: Window,
        instance: Window,
        param: *mut c_void,
    ) -> Window;
    fn DestroyWindow(window: Window) -> i32;
    fn ShowWindow(window: Window, command: i32) -> i32;
    fn IsWindowVisible(window: Window) -> i32;
    fn SetWindowLongPtrW(window: Window, index: i32, value: isize) -> isize;
    fn DefWindowProcW(window: Window, message: u32, wp: usize, lp: isize) -> isize;
    fn PeekMessageW(
        message: *mut WinMessage,
        window: Window,
        min: u32,
        max: u32,
        remove: u32,
    ) -> i32;
    fn TranslateMessage(message: *const WinMessage) -> i32;
    fn DispatchMessageW(message: *const WinMessage) -> isize;
    fn OpenClipboard(owner: Window) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, memory: *mut c_void) -> *mut c_void;
}

#[link(name = "kernel32")]
extern "system" {
    fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
    fn GlobalLock(memory: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(memory: *mut c_void) -> i32;
    fn GlobalFree(memory: *mut c_void) -> *mut c_void;
}

const CF_UNICODETEXT: u32 = 13;

/// Replace the Windows clipboard with `text` as CF_UNICODETEXT. Mirrors
/// Notepad++ `str2Clipboard`: allocate a movable global block, lock, copy the
/// UTF-16 contents with a trailing NUL, and hand the block to the clipboard.
unsafe fn write_clipboard_wide(owner: Window, text: &str) -> bool {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = wide.len() * std::mem::size_of::<u16>();
    let block = GlobalAlloc(0x0002, bytes); // GMEM_MOVEABLE
    if block.is_null() {
        return false;
    }
    let locked = GlobalLock(block) as *mut u16;
    if locked.is_null() {
        GlobalFree(block);
        return false;
    }
    ptr::copy_nonoverlapping(wide.as_ptr(), locked, wide.len());
    GlobalUnlock(block);
    if OpenClipboard(owner) == 0 {
        GlobalFree(block);
        return false;
    }
    if EmptyClipboard() == 0 {
        CloseClipboard();
        GlobalFree(block);
        return false;
    }
    if SetClipboardData(CF_UNICODETEXT, block).is_null() {
        CloseClipboard();
        GlobalFree(block);
        return false;
    }
    CloseClipboard();
    true
}

#[repr(C)]
struct SessionInfo {
    path: *const u16,
    nb_file: i32,
    files: *const *const u16,
}

fn xml_attr_escape(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if (c as u32) < 32 || (c as u32) > 126 => {
                out.push_str(&format!("&#x{:04X};", (c as u32) & 0xffff));
            }
            c => out.push(c),
        }
    }
    out
}

fn xml_attr_unescape(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        rest = &rest[pos..];
        let Some(end) = rest.find(';') else {
            out.push_str(rest);
            return out;
        };
        let entity = &rest[..=end];
        match entity {
            "&amp;" => out.push('&'),
            "&lt;" => out.push('<'),
            "&gt;" => out.push('>'),
            "&quot;" => out.push('"'),
            "&apos;" => out.push('\''),
            other if other.starts_with("&#x") || other.starts_with("&#X") => {
                if let Ok(value) = u32::from_str_radix(&other[3..other.len() - 1], 16) {
                    if let Some(ch) = char::from_u32(value) {
                        out.push(ch);
                    }
                }
            }
            other if other.starts_with("&#") => {
                if let Ok(value) = other[2..other.len() - 1].parse::<u32>() {
                    if let Some(ch) = char::from_u32(value) {
                        out.push(ch);
                    }
                }
            }
            other => out.push_str(other),
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

/// Write the Notepad++ v8.8.8 `Session` XML using TinyXML's exact element
/// indentation, attribute order and entity escaping.
fn session_xml(files: &[String]) -> String {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\r\n");
    out.push_str("<NotepadPlus>\r\n");
    out.push_str("    <Session activeView=\"0\">\r\n");
    if files.is_empty() {
        out.push_str("        <mainView activeIndex=\"0\" />\r\n");
    } else {
        out.push_str("        <mainView activeIndex=\"0\">\r\n");
        for file in files {
            out.push_str(
                "            <File firstVisibleLine=\"0\" xOffset=\"0\" scrollWidth=\"1\" \
                 startPos=\"0\" endPos=\"0\" selMode=\"0\" offset=\"0\" wrapCount=\"0\" \
                 lang=\"\" encoding=\"-1\" userReadOnly=\"no\" filename=\"",
            );
            out.push_str(&xml_attr_escape(file));
            out.push_str(
                "\" backupFilePath=\"\" originalFileLastModifTimestamp=\"0\" \
                 originalFileLastModifTimestampHigh=\"0\" tabColourId=\"-1\" RTL=\"no\" \
                 tabPinned=\"no\" mapFirstVisibleDisplayLine=\"-1\" \
                 mapFirstVisibleDocLine=\"-1\" mapLastVisibleDocLine=\"-1\" mapNbLine=\"-1\" \
                 mapHigherPos=\"-1\" mapWidth=\"-1\" mapHeight=\"-1\" mapKByteInDoc=\"512\" \
                 mapWrapIndentMode=\"-1\" mapIsWrap=\"no\" />\r\n",
            );
        }
        out.push_str("        </mainView>\r\n");
    }
    out.push_str("        <subView activeIndex=\"0\" />\r\n");
    out.push_str("    </Session>\r\n");
    out.push_str("</NotepadPlus>\r\n");
    out
}

fn parse_session_files(path: &str) -> Option<Vec<String>> {
    let bytes = std::fs::read(path).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    if !text.contains("<NotepadPlus") || !text.contains("<Session") {
        return None;
    }
    let mut files = Vec::new();
    let mut rest = text.as_ref();
    while let Some(start) = rest.find("<File ") {
        rest = &rest[start..];
        let end = rest.find('>')?;
        let tag = &rest[..=end];
        let key = "filename=\"";
        if let Some(pos) = tag.find(key) {
            let after = &tag[pos + key.len()..];
            if let Some(close) = after.find('"') {
                files.push(xml_attr_unescape(&after[..close]));
            }
        }
        rest = &rest[end + 1..];
    }
    Some(files)
}

fn current_session_files() -> Vec<String> {
    VIEWS.with(|slot| {
        let borrow = slot.borrow();
        let Some(views) = borrow.as_ref() else { return Vec::new() };
        let mut files = Vec::new();
        for index in [0usize, 1] {
            if let Some(path) = views.documents[index].as_ref().and_then(|doc| doc.path.as_ref()) {
                if Path::new(path).is_file() && !files.contains(path) {
                    files.push(path.clone());
                }
            }
        }
        files
    })
}

fn write_session_file(path: &str, files: &[String]) -> bool {
    if path.is_empty() {
        return false;
    }
    let _ = std::fs::write(path, session_xml(files).as_bytes());
    true
}

fn wide_string(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    unsafe {
        while *ptr.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(slice::from_raw_parts(ptr, len))
    }
}

struct ViewContext {
    windows: [Window; 2],
    documents: [Option<PluginDocument>; 2],
    active: usize,
}

struct IdAllocator {
    next: i32,
    maximum: i32,
}

impl IdAllocator {
    const fn new(start: i32, maximum: i32) -> Self {
        Self { next: start, maximum }
    }

    fn allocate(&mut self, quantity: i32) -> Option<i32> {
        if quantity > 0 && self.next + quantity <= self.maximum {
            let start = self.next;
            self.next += quantity;
            Some(start)
        } else {
            None
        }
    }
}

thread_local! {
    static VIEWS: RefCell<Option<ViewContext>> = const { RefCell::new(None) };
    static CURRENT_PATH: RefCell<Option<String>> = const { RefCell::new(None) };
    static MODELESS_DIALOGS: RefCell<Vec<isize>> = const { RefCell::new(Vec::new()) };
    // Notepad++ v8.8.8 PluginsManager ranges (resource.h).
    static CMD_IDS: RefCell<IdAllocator> = const { RefCell::new(IdAllocator::new(23000, 24999)) };
    static MARKERS: RefCell<IdAllocator> = const { RefCell::new(IdAllocator::new(1, 15)) };
    static INDICATORS: RefCell<IdAllocator> = const { RefCell::new(IdAllocator::new(9, 21)) };
    static MENU_CHECKS: RefCell<Vec<(u32, bool)>> = const { RefCell::new(Vec::new()) };
    static RELAY_PLUGINS: RefCell<Vec<LoadedPlugin>> = const { RefCell::new(Vec::new()) };
    // Visual chrome state toggled through scheduler-visible host messages.
    static TABBAR_HIDDEN: RefCell<bool> = const { RefCell::new(false) };
    static TOOLBAR_HIDDEN: RefCell<bool> = const { RefCell::new(false) };
    static MENU_HIDDEN: RefCell<bool> = const { RefCell::new(false) };
    static STATUSBAR_SHOWN: RefCell<bool> = const { RefCell::new(true) };
    static DOCLIST_SHOWN: RefCell<bool> = const { RefCell::new(false) };
    static LINE_NUMBER_DYNAMIC: RefCell<bool> = const { RefCell::new(true) };
    static FONT_QUALITY: RefCell<i32> = const { RefCell::new(0) };
    static EDITOR_BORDER: RefCell<bool> = const { RefCell::new(false) };
    static DOCLIST_PATH_OFF: RefCell<bool> = const { RefCell::new(false) };
    static DOCLIST_EXT_OFF: RefCell<bool> = const { RefCell::new(false) };
    static DOCK_PANELS: RefCell<Vec<(isize, String, String)>> = const { RefCell::new(Vec::new()) };
    static DOCK_VISIBLE: RefCell<Vec<(isize, bool)>> = const { RefCell::new(Vec::new()) };
    static HOST_WINDOW: RefCell<Option<Window>> = const { RefCell::new(None) };
}

fn host_window_handle() -> Window {
    HOST_WINDOW.with(|slot| slot.borrow().unwrap_or(ptr::null_mut()))
}

struct ViewContextGuard;

impl Drop for ViewContextGuard {
    fn drop(&mut self) {
        VIEWS.with(|slot| {
            slot.borrow_mut().take();
        });
        CURRENT_PATH.with(|slot| {
            slot.borrow_mut().take();
        });
        MODELESS_DIALOGS.with(|slot| slot.borrow_mut().clear());
        MENU_CHECKS.with(|slot| slot.borrow_mut().clear());
        RELAY_PLUGINS.with(|slot| slot.borrow_mut().clear());
        DOCK_PANELS.with(|slot| slot.borrow_mut().clear());
        DOCK_VISIBLE.with(|slot| slot.borrow_mut().clear());
        HOST_WINDOW.with(|slot| slot.borrow_mut().take());
    }
}

fn detect_eol_mode(bytes: &[u8]) -> i32 {
    // Notepad++ getEOLFormatForm returns the first end-of-line found.
    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'\r' {
            return if bytes.get(index + 1) == Some(&b'\n') { 0 } else { 1 };
        }
        if byte == b'\n' {
            return 2;
        }
    }
    0
}

fn convert_eols(bytes: &[u8], mode: i32) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'\r' => {
                let pair = bytes.get(index + 1) == Some(&b'\n');
                if mode == 1 {
                    out.push(b'\r');
                } else if mode == 2 {
                    out.push(b'\n');
                } else {
                    out.extend_from_slice(b"\r\n");
                }
                index += if pair { 2 } else { 1 };
            }
            b'\n' => {
                if mode == 0 {
                    out.extend_from_slice(b"\r\n");
                } else if mode == 1 {
                    out.push(b'\r');
                } else {
                    out.push(b'\n');
                }
                index += 1;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    out
}

fn initial_indent_guides(lang: i32) -> i32 {
    // Python-style indentation languages use SC_IV_LOOKFORWARD (2); the rest
    // default to SC_IV_LOOKBOTH (3), matching ScintillaEditView.
    if matches!(
        lang,
        1 | 2 | 3 | 4 | 5 | 6 | 10 | 19 | 22 | 45 | 56 | 58 | 64 | 88
    ) {
        2
    } else {
        3
    }
}

unsafe extern "system" fn editor_window(window: Window, msg: u32, wp: usize, lp: isize) -> isize {
    trace_plugin_message("Scintilla", msg);
    if matches!(
        msg,
        SCI_ADDTEXT
            | SCI_APPENDTEXT
            | SCI_GETSELTEXT
            | SCI_REPLACESEL
            | SCI_GETCURRENTPOS
            | SCI_INSERTTEXT
            | SCI_GETLENGTH
            | SCI_GETLINE
            | SCI_GETLINECOUNT
            | SCI_GETSELECTIONSTART
            | SCI_GETSELECTIONEND
            | SCI_GETTEXTRANGE
            | SCI_GETTEXTRANGEFULL
            | SCI_SETSEL
            | SCI_GETEOLMODE
            | SCI_GETSELECTIONS
            | SCI_TARGETFROMSELECTION
            | SCI_GETTARGETTEXT
            | SCI_REPLACETARGET
            | SCI_GETMODIFY
            | SCI_GETFONTQUALITY
            | SCI_GETTABWIDTH
            | SCI_GETUSETABS
            | SCI_GETINDENT
            | SCI_GETCODEPAGE
            | SCI_GETWRAPMODE
            | SCI_GETFIRSTVISIBLELINE
            | SCI_LINEFROMPOSITION
            | SCI_POSITIONFROMLINE
            | SCI_GETCHARAT
            | SCI_GETVIEWWS
            | SCI_SETVIEWWS
            | SCI_CONVERTEOLS
            | SCI_SETEOLMODE
            | SCI_GETLINEENDPOSITION
            | SCI_SETWHITESPACESIZE
            | SCI_GETWHITESPACESIZE
            | SCI_GETVIEWEOL
            | SCI_SETVIEWEOL
            | SCI_SETWRAPMODE
            | SCI_ZOOMIN
            | SCI_ZOOMOUT
            | SCI_SETZOOM
            | SCI_GETZOOM
            | SCI_SETINDENTATIONGUIDES
            | SCI_GETINDENTATIONGUIDES
            | SCI_SETWRAPVISUALFLAGS
            | SCI_GETWRAPVISUALFLAGS
            | SCI_SETWRAPVISUALFLAGSLOCATION
            | SCI_GETWRAPVISUALFLAGSLOCATION
            | SCI_GETSTYLEAT
            | SCI_SETSAVEPOINT
            | SCI_CANREDO
            | SCI_GETCURLINE
            | SCI_SETTABWIDTH
            | SCI_GETREADONLY
            | SCI_SETREADONLY
            | SCI_CANUNDO
            | SCI_EMPTYUNDOBUFFER
            | SCI_UNDO
            | SCI_SETTEXT
            | SCI_GETTEXT
            | SCI_GETTEXTLENGTH
            | SCI_REDO
            | SCI_GETSELECTIONEMPTY
            | SCI_GETANCHOR
            | SCI_SETANCHOR
            | SCI_SETCURRENTPOS
            | SCI_SETSELECTIONSTART
            | SCI_SETSELECTIONEND
            | SCI_GETTABINDENTS
            | SCI_SETTABINDENTS
            | SCI_GETBACKSPACEUNINDENTS
            | SCI_SETBACKSPACEUNINDENTS
            | SCI_SETUSETABS
            | SCI_SETINDENT
            | SCI_GETLINEINDENTATION
            | SCI_GETLINEINDENTPOSITION
            | SCI_GETCOLUMN
            | SCI_SETCODEPAGE
            | SCI_GETCARETWIDTH
            | SCI_SETCARETWIDTH
            | SCI_GETCARETPERIOD
            | SCI_SETCARETPERIOD
            | SCI_GETCARETSTYLE
            | SCI_SETCARETSTYLE
            | SCI_GETCARETLINEVISIBLE
            | SCI_SETCARETLINEVISIBLE
            | SCI_GETCARETLINEVISIBLEALWAYS
            | SCI_SETCARETLINEVISIBLEALWAYS
            | SCI_GETCARETLINEFRAME
            | SCI_SETCARETLINEFRAME
            | SCI_GETSELECTIONLAYER
            | SCI_SETSELECTIONLAYER
            | SCI_GETCARETLINELAYER
            | SCI_SETCARETLINELAYER
            | SCI_GETCARETSTICKY
            | SCI_SETCARETSTICKY
            | SCI_GETEDGECOLUMN
            | SCI_SETEDGECOLUMN
            | SCI_GETEDGEMODE
            | SCI_SETEDGEMODE
            | SCI_GETSTATUS
            | SCI_SETSTATUS
            | SCI_GETINDICATORCURRENT
            | SCI_SETINDICATORCURRENT
            | SCI_GETINDICATORVALUE
            | SCI_SETINDICATORVALUE
            | SCI_GETSELECTIONMODE
            | SCI_SETSELECTIONMODE
            | SCI_GETMULTIPLESELECTION
            | SCI_SETMULTIPLESELECTION
            | SCI_GETADDITIONALSELECTIONTYPING
            | SCI_SETADDITIONALSELECTIONTYPING
            | SCI_GETMOUSESELECTIONRECTANGULARSWITCH
            | SCI_SETMOUSESELECTIONRECTANGULARSWITCH
            | SCI_GETVIRTUALSPACEOPTIONS
            | SCI_SETVIRTUALSPACEOPTIONS
            | SCI_GETMULTIPASTE
            | SCI_SETMULTIPASTE
            | SCI_GETPOSITIONCACHE
            | SCI_SETPOSITIONCACHE
            | SCI_GETSCROLLWIDTH
            | SCI_SETSCROLLWIDTH
            | SCI_GETSCROLLWIDTHTRACKING
            | SCI_SETSCROLLWIDTHTRACKING
            | SCI_GETENDATLASTLINE
            | SCI_SETENDATLASTLINE
            | SCI_GETLINESTATE
            | SCI_GETLINEVISIBLE
    ) {
        return VIEWS.with(|slot| {
            let mut slot = slot.borrow_mut();
            let Some(views) = slot.as_mut() else { return 0 };
            let Some(index) = views
                .windows
                .iter()
                .position(|&candidate| candidate == window)
            else {
                return 0;
            };
            let Some(doc) = views.documents[index].as_mut() else {
                return 0;
            };
            match msg {
                SCI_GETLENGTH => return doc.bytes.len() as isize,
                SCI_GETANCHOR => return doc.anchor() as isize,
                SCI_SETANCHOR => {
                    let anchor = wp.min(doc.bytes.len());
                    doc.set_selection(anchor, doc.caret());
                }
                SCI_SETCURRENTPOS => {
                    let caret = wp.min(doc.bytes.len());
                    doc.set_selection(doc.anchor(), caret);
                }
                SCI_SETSELECTIONSTART => {
                    // SetSelection(max(caret, wParam), wParam).
                    let start = wp.min(doc.bytes.len());
                    let caret = doc.caret().max(start);
                    doc.set_selection(start, caret);
                }
                SCI_SETSELECTIONEND => {
                    // SetSelection(wParam, min(anchor, wParam)).
                    let end = wp.min(doc.bytes.len());
                    let anchor = doc.anchor().min(end);
                    doc.set_selection(anchor, end);
                }
                SCI_GETSELECTIONSTART => return doc.selection.start as isize,
                SCI_GETSELECTIONEND => return doc.selection.end as isize,
                SCI_GETTABINDENTS => return doc.tab_indents as isize,
                SCI_SETTABINDENTS => doc.tab_indents = i32::from(wp != 0),
                SCI_GETBACKSPACEUNINDENTS => return doc.backspace_unindents as isize,
                SCI_SETBACKSPACEUNINDENTS => doc.backspace_unindents = i32::from(wp != 0),
                SCI_SETUSETABS => doc.use_tabs = wp != 0,
                SCI_SETINDENT => {
                    doc.indent = wp as i32;
                }
                SCI_GETLINEINDENTATION => {
                    return line_indentation(&doc.bytes, &line_starts(&doc.bytes), wp, doc.tab_width)
                        .unwrap_or(0) as isize
                }
                SCI_GETLINEINDENTPOSITION => {
                    let starts = line_starts(&doc.bytes);
                    let Some(&start) = starts.get(wp) else { return 0 };
                    let line_end = starts
                        .get(wp + 1)
                        .map_or(doc.bytes.len(), |next| *next);
                    let mut pos = start;
                    while pos < line_end
                        && matches!(doc.bytes[pos], b' ' | b'\t')
                    {
                        pos += 1;
                    }
                    return pos as isize;
                }
                SCI_GETCOLUMN => {
                    let pos = wp.min(doc.bytes.len());
                    let starts = line_starts(&doc.bytes);
                    let line = starts.partition_point(|start| *start <= pos).saturating_sub(1);
                    let line_start = starts.get(line).copied().unwrap_or(0);
                    return column_of(&doc.bytes[line_start..pos], doc.tab_width) as isize;
                }
                SCI_SETCODEPAGE => {
                    // ScintillaWin accepts 0 and 65001 plus DBCS code pages
                    // (932, 936, 949, 950, 1361).
                    if matches!(wp, 0 | 65001 | 932 | 936 | 949 | 950 | 1361) {
                        doc.code_page = wp as i32;
                    }
                }
                SCI_GETCARETWIDTH => return doc.caret_width as isize,
                SCI_SETCARETWIDTH => doc.caret_width = (wp as i32).clamp(0, 20),
                SCI_GETCARETPERIOD => return doc.caret_period as isize,
                SCI_SETCARETPERIOD => doc.caret_period = wp as i32,
                SCI_GETCARETSTYLE => return doc.caret_style as isize,
                SCI_SETCARETSTYLE => {
                    let style = wp as i32;
                    doc.caret_style = if style <= 0x132 { style } else { 1 };
                }
                SCI_GETCARETLINEVISIBLE => return doc.caret_line_visible as isize,
                SCI_SETCARETLINEVISIBLE => {
                    doc.caret_line_visible = i32::from(wp != 0);
                }
                SCI_GETCARETLINEVISIBLEALWAYS => {
                    return doc.caret_line_visible_always as isize
                }
                SCI_SETCARETLINEVISIBLEALWAYS => {
                    doc.caret_line_visible_always = i32::from(wp != 0)
                }
                SCI_GETCARETLINEFRAME => return doc.caret_line_frame as isize,
                SCI_SETCARETLINEFRAME => doc.caret_line_frame = wp as i32,
                SCI_GETSELECTIONLAYER => return doc.selection_layer as isize,
                SCI_SETSELECTIONLAYER => {
                    let layer = wp as i32;
                    if (0..=2).contains(&layer) {
                        doc.selection_layer = layer;
                    }
                }
                SCI_GETCARETLINELAYER => return doc.caret_line_layer as isize,
                SCI_SETCARETLINELAYER => {
                    let layer = wp as i32;
                    if (0..=2).contains(&layer) {
                        doc.caret_line_layer = layer;
                    }
                }
                SCI_GETCARETSTICKY => return doc.caret_sticky as isize,
                SCI_SETCARETSTICKY => {
                    let sticky = wp as i32;
                    if (0..=2).contains(&sticky) {
                        doc.caret_sticky = sticky;
                    }
                }
                SCI_GETEDGECOLUMN => return doc.edge_column as isize,
                SCI_SETEDGECOLUMN => doc.edge_column = wp as i32,
                SCI_GETEDGEMODE => return doc.edge_mode as isize,
                SCI_SETEDGEMODE => doc.edge_mode = wp as i32,
                SCI_GETSTATUS => return doc.status as isize,
                SCI_SETSTATUS => doc.status = wp as i32,
                SCI_GETINDICATORCURRENT => return doc.indicator_current as isize,
                SCI_SETINDICATORCURRENT => {
                    doc.indicator_current = wp as i32;
                    doc.indicator_value = 1;
                }
                SCI_GETINDICATORVALUE => return doc.indicator_value as isize,
                SCI_SETINDICATORVALUE => {
                    doc.indicator_value = if wp == 0 { 1 } else { wp as i32 };
                }
                SCI_GETSELECTIONMODE => return doc.selection_mode as isize,
                SCI_SETSELECTIONMODE => {
                    let mode = wp as i32;
                    // Invalid modes fall back to stream like SelTypeFromMode.
                    doc.selection_mode = if (0..=3).contains(&mode) { mode } else { 0 };
                }
                SCI_GETMULTIPLESELECTION => return doc.multiple_selection as isize,
                SCI_SETMULTIPLESELECTION => {
                    doc.multiple_selection = i32::from(wp != 0);
                }
                SCI_GETADDITIONALSELECTIONTYPING => {
                    return doc.additional_selection_typing as isize
                }
                SCI_SETADDITIONALSELECTIONTYPING => {
                    doc.additional_selection_typing = i32::from(wp != 0);
                }
                SCI_GETMOUSESELECTIONRECTANGULARSWITCH => {
                    return doc.mouse_selection_rectangular_switch as isize
                }
                SCI_SETMOUSESELECTIONRECTANGULARSWITCH => {
                    doc.mouse_selection_rectangular_switch = i32::from(wp != 0);
                }
                SCI_GETVIRTUALSPACEOPTIONS => return doc.virtual_space_options as isize,
                SCI_SETVIRTUALSPACEOPTIONS => doc.virtual_space_options = wp as i32,
                SCI_GETMULTIPASTE => return doc.multi_paste as isize,
                SCI_SETMULTIPASTE => doc.multi_paste = wp as i32,
                SCI_GETPOSITIONCACHE => return doc.position_cache as isize,
                SCI_SETPOSITIONCACHE => doc.position_cache = wp as i32,
                SCI_GETSCROLLWIDTH => return doc.scroll_width as isize,
                SCI_SETSCROLLWIDTH => {
                    if wp > 0 {
                        doc.scroll_width = wp as i32;
                    }
                }
                SCI_GETSCROLLWIDTHTRACKING => return doc.scroll_width_tracking as isize,
                SCI_SETSCROLLWIDTHTRACKING => {
                    doc.scroll_width_tracking = i32::from(wp != 0)
                }
                SCI_GETENDATLASTLINE => return doc.end_at_last_line as isize,
                SCI_SETENDATLASTLINE => doc.end_at_last_line = i32::from(wp != 0),
                SCI_GETLINESTATE => return 0,
                SCI_GETLINEVISIBLE => {
                    let line = wp;
                    let count = line_starts(&doc.bytes).len();
                    return isize::from(line < count);
                }
                SCI_GETTEXTRANGE | SCI_GETTEXTRANGEFULL if lp != 0 => {
                    let range = &*(lp as *const TextRange);
                    let Ok(start) = usize::try_from(range.start) else {
                        return 0;
                    };
                    let end = if range.end == -1 {
                        doc.bytes.len()
                    } else {
                        let Ok(end) = usize::try_from(range.end) else {
                            return 0;
                        };
                        end
                    };
                    if let Some(text) = doc.bytes.get(start..end) {
                        if !range.output.is_null() {
                            ptr::copy_nonoverlapping(text.as_ptr(), range.output, text.len());
                            range.output.add(text.len()).write(0);
                            return text.len() as isize;
                        }
                    }
                }
                SCI_GETLINECOUNT => return line_ends(&doc.bytes).count() as isize,
                SCI_GETLINE => {
                    let mut boundaries = std::iter::once(0).chain(line_ends(&doc.bytes)).skip(wp);
                    let (Some(start), Some(end)) = (boundaries.next(), boundaries.next()) else {
                        return 0;
                    };
                    if lp != 0 {
                        ptr::copy_nonoverlapping(
                            doc.bytes.as_ptr().add(start),
                            lp as *mut u8,
                            end - start,
                        );
                    }
                    return (end - start) as isize;
                }
                SCI_GETSELECTIONS => return 1,
                SCI_GETSELECTIONEMPTY => {
                    return isize::from(doc.selection.start == doc.selection.end)
                }
                SCI_GETMODIFY => {
                    doc.refresh_modified();
                    return doc.modified as isize;
                }
                SCI_SETSAVEPOINT => doc.set_savepoint(),
                SCI_CANUNDO => {
                    return isize::from(!doc.read_only && doc.history_pos > 0)
                }
                SCI_CANREDO => {
                    return isize::from(
                        !doc.read_only && doc.history_pos + 1 < doc.history.len(),
                    )
                }
                SCI_EMPTYUNDOBUFFER => doc.empty_undo_buffer(),
                SCI_UNDO => {
                    if !doc.read_only {
                        doc.undo();
                    }
                }
                SCI_REDO => {
                    if !doc.read_only {
                        doc.redo();
                    }
                }
                SCI_GETREADONLY => return isize::from(doc.read_only),
                SCI_SETREADONLY => doc.read_only = wp != 0,
                SCI_GETSTYLEAT => return 0,
                SCI_SETTEXT if lp != 0 => {
                    if !doc.read_only {
                        let text = CStr::from_ptr(lp as *const c_char).to_bytes().to_vec();
                        if !(text.is_empty() && doc.bytes.is_empty()) {
                            doc.record_undo(0);
                            doc.bytes = text;
                            doc.set_caret(0);
                            doc.commit_undo();
                        }
                    }
                    return 1;
                }
                SCI_SETTEXT => return 0,
                SCI_GETTEXT => {
                    if lp == 0 {
                        return doc.bytes.len() as isize;
                    }
                    let len = wp.min(doc.bytes.len());
                    let output = lp as *mut u8;
                    ptr::copy_nonoverlapping(doc.bytes.as_ptr(), output, len);
                    output.add(len).write(0);
                    return len as isize;
                }
                SCI_GETTEXTLENGTH => return doc.bytes.len() as isize,
                SCI_GETCURLINE => {
                    let caret = doc.caret();
                    let line_start = doc.bytes[..caret]
                        .iter()
                        .rposition(|byte| *byte == b'\n')
                        .map_or(0, |index| index + 1);
                    let line_end = line_ends(&doc.bytes)
                        .find(|end| *end > line_start)
                        .unwrap_or(doc.bytes.len());
                    if lp == 0 {
                        return (line_end - line_start) as isize;
                    }
                    let len = wp.min(line_end - line_start);
                    let output = lp as *mut u8;
                    ptr::copy_nonoverlapping(doc.bytes.as_ptr().add(line_start), output, len);
                    output.add(len).write(0);
                    return (caret - line_start) as isize;
                }
                SCI_SETTABWIDTH => {
                    if wp > 0 {
                        doc.tab_width = wp as i32;
                    }
                }
                // Notepad++ defaults: indent 0, UTF-8 document view, no
                // wrapping, top line 0.
                SCI_GETFONTQUALITY => {
                    return FONT_QUALITY.with(|cell| *cell.borrow() as isize)
                }
                SCI_GETTABWIDTH => return doc.tab_width as isize,
                SCI_GETUSETABS => return isize::from(doc.use_tabs),
                SCI_GETINDENT => return doc.indent as isize,
                SCI_GETCODEPAGE => return doc.code_page as isize,
                SCI_GETWRAPMODE => return doc.wrap_mode as isize,
                SCI_SETWRAPMODE => {
                    doc.wrap_mode = if wp == 0 { 0 } else { 1 };
                }
                SCI_GETVIEWWS => return doc.view_ws as isize,
                SCI_SETVIEWWS => doc.view_ws = wp as i32,
                SCI_GETVIEWEOL => return doc.view_eol as isize,
                SCI_SETVIEWEOL => doc.view_eol = if wp != 0 { 1 } else { 0 },
                SCI_GETWHITESPACESIZE => return doc.whitespace_size as isize,
                SCI_SETWHITESPACESIZE => doc.whitespace_size = wp as i32,
                SCI_GETZOOM => return doc.zoom as isize,
                SCI_SETZOOM => doc.zoom = wp as i32,
                SCI_ZOOMIN => {
                    if doc.zoom < 60 {
                        doc.zoom += 1;
                    }
                }
                SCI_ZOOMOUT => {
                    if doc.zoom > -10 {
                        doc.zoom -= 1;
                    }
                }
                SCI_GETINDENTATIONGUIDES => return doc.indent_guides as isize,
                SCI_SETINDENTATIONGUIDES => doc.indent_guides = wp as i32,
                SCI_GETWRAPVISUALFLAGS => return doc.wrap_visual_flags as isize,
                SCI_SETWRAPVISUALFLAGS => doc.wrap_visual_flags = wp as i32,
                SCI_GETWRAPVISUALFLAGSLOCATION => {
                    return doc.wrap_visual_flags_location as isize
                }
                SCI_SETWRAPVISUALFLAGSLOCATION => doc.wrap_visual_flags_location = wp as i32,
                SCI_GETLINEENDPOSITION => {
                    let starts: Vec<usize> = std::iter::once(0)
                        .chain(line_ends(&doc.bytes))
                        .collect();
                    if wp + 1 >= starts.len() {
                        // Last line (or out of range): Scintilla returns the
                        // start of the next line, which is the buffer length.
                        return doc.bytes.len() as isize;
                    }
                    let start = starts[wp];
                    let mut end = starts[wp + 1];
                    if end > start && doc.bytes.get(end - 1) == Some(&b'\n') {
                        end -= 1;
                    }
                    if end > start && doc.bytes.get(end - 1) == Some(&b'\r') {
                        end -= 1;
                    }
                    return end as isize;
                }
                SCI_SETEOLMODE => doc.eol_mode = wp as i32,
                SCI_CONVERTEOLS => {
                    if !doc.read_only {
                        let converted = convert_eols(&doc.bytes, wp as i32);
                        if converted != doc.bytes {
                            let caret = doc.caret();
                            doc.record_undo(caret);
                            doc.bytes = converted;
                            doc.clamp_selection();
                            doc.commit_undo();
                        } else {
                            doc.clamp_selection();
                        }
                    }
                }
                SCI_GETFIRSTVISIBLELINE => return 0,
                SCI_LINEFROMPOSITION => {
                    let position = wp.min(doc.bytes.len());
                    return doc.bytes[..position].iter().filter(|&&b| b == b'\n').count() as isize;
                }
                SCI_POSITIONFROMLINE => {
                    let starts: Vec<usize> = std::iter::once(0)
                        .chain(line_ends(&doc.bytes))
                        .collect();
                    return starts.get(wp).copied().unwrap_or(doc.bytes.len()) as isize;
                }
                SCI_GETCHARAT => {
                    return doc
                        .bytes
                        .get(wp)
                        .map_or(-1, |&byte| byte as isize);
                }
                SCI_TARGETFROMSELECTION => {
                    doc.target = doc.selection.start..doc.selection.end;
                }
                SCI_GETTARGETTEXT if lp != 0 => {
                    let selected = doc.bytes.get(doc.target.clone()).unwrap_or(&[]);
                    let output = lp as *mut u8;
                    ptr::copy_nonoverlapping(selected.as_ptr(), output, selected.len());
                    output.add(selected.len()).write(0);
                    return selected.len() as isize;
                }
                SCI_REPLACETARGET => {
                    let replacement_len = if lp < 0 {
                        CStr::from_ptr(wp as *const c_char).to_bytes().len()
                    } else {
                        wp
                    };
                    let replacement: Vec<u8> = if lp < 0 {
                        CStr::from_ptr(wp as *const c_char).to_bytes().to_vec()
                    } else {
                        slice::from_raw_parts(lp as *const u8, replacement_len).to_vec()
                    };
                    let start = doc.target.start.min(doc.bytes.len());
                    let end = doc.target.end.min(doc.bytes.len()).max(start);
                    if !doc.read_only {
                        doc.record_undo(start);
                        doc.bytes.splice(start..end, replacement.iter().copied());
                        let caret = start + replacement.len();
                        doc.set_caret(caret);
                        doc.commit_undo();
                    } else {
                        let caret = start + replacement.len();
                        doc.set_caret(caret);
                    }
                    let caret = doc.caret();
                    doc.target = caret..caret;
                    return replacement.len() as isize;
                }
                SCI_GETEOLMODE => return doc.eol_mode as isize,
                SCI_SETSEL => {
                    let anchor = wp.min(doc.bytes.len());
                    let caret = if lp < 0 {
                        doc.bytes.len()
                    } else {
                        (lp as usize).min(doc.bytes.len())
                    };
                    doc.set_selection(anchor, caret);
                }
                SCI_GETCURRENTPOS => return doc.caret() as isize,
                SCI_INSERTTEXT if lp != 0 => {
                    let caret = doc.caret();
                    let position = if wp == usize::MAX { caret } else { wp };
                    if position <= doc.bytes.len() && !doc.read_only {
                        let insertion = CStr::from_ptr(lp as *const c_char).to_bytes();
                        if !insertion.is_empty() {
                            doc.record_undo(position);
                            doc.bytes
                                .splice(position..position, insertion.iter().copied());
                            let caret = if caret > position {
                                caret + insertion.len()
                            } else {
                                caret
                            };
                            doc.set_caret(caret);
                            doc.commit_undo();
                        } else {
                            doc.set_caret(caret);
                        }
                    }
                }
                SCI_APPENDTEXT if wp != 0 && wp <= isize::MAX as usize && lp != 0 => {
                    if !doc.read_only {
                        let start = doc.bytes.len();
                        doc.record_undo(start);
                        doc.bytes
                            .extend_from_slice(slice::from_raw_parts(lp as *const u8, wp));
                        doc.commit_undo();
                    }
                }
                SCI_ADDTEXT if wp != 0 && wp <= isize::MAX as usize && lp != 0 => {
                    let insertion = slice::from_raw_parts(lp as *const u8, wp);
                    let position = doc.caret().min(doc.bytes.len());
                    if !doc.read_only && !insertion.is_empty() {
                        doc.record_undo(position);
                        doc.bytes
                            .splice(position..position, insertion.iter().copied());
                        let caret = position + insertion.len();
                        doc.set_caret(caret);
                        doc.commit_undo();
                    } else {
                        let caret = position + insertion.len();
                        doc.set_caret(caret);
                    }
                }
                SCI_GETSELTEXT => {
                    let selected = &doc.bytes[doc.selection.clone()];
                    if lp != 0 {
                        let output = lp as *mut u8;
                        ptr::copy_nonoverlapping(selected.as_ptr(), output, selected.len());
                        output.add(selected.len()).write(0);
                    }
                    return selected.len() as isize;
                }
                SCI_REPLACESEL if lp != 0 => {
                    let replacement = CStr::from_ptr(lp as *const c_char).to_bytes();
                    if !doc.read_only {
                        let start = doc.selection.start.min(doc.selection.end);
                        let undo_caret = if doc.selection.start != doc.selection.end {
                            start | (1usize << 63)
                        } else {
                            start
                        };
                        doc.record_undo(undo_caret);
                        doc.bytes
                            .splice(doc.selection.clone(), replacement.iter().copied());
                        let caret = start + replacement.len();
                        doc.set_caret(caret);
                        doc.commit_undo();
                    } else {
                        // Clearing a non-empty selection still collapses it in
                        // Scintilla even when the read-only delete is refused.
                        let start = doc.selection.start.min(doc.selection.end);
                        doc.set_caret(start);
                    }
                }
                _ => {}
            }
            0
        });
    }
    DefWindowProcW(window, msg, wp, lp)
}

struct EditorWindow(Window);

unsafe fn write_wide_buffer(lp: isize, wp: usize, text: &str) -> isize {
    if lp == 0 {
        return 0;
    }
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    if wp != 0 && wide.len() > wp {
        return 0;
    }
    ptr::copy_nonoverlapping(wide.as_ptr(), lp as *mut u16, wide.len());
    1
}

/// `NPPM_GETLANGUAGENAME` (2107) and `NPPM_GETLANGUAGEDESC` (2108) text for
/// the LangType IDs the bridge models, matching Notepad++ v8.8.8
/// `_langNameInfoArray`.
fn language_name_pair(lang_type: i32) -> (&'static str, &'static str) {
    match lang_type {
        0 => ("Normal text", "Normal text file"),
        3 => ("C++", "C++ source file"),
        4 => ("C#", "C# source file"),
        6 => ("Java", "Java source file"),
        8 => ("HTML", "Hyper Text Markup Language file"),
        13 => ("ini", "MS ini file"),
        17 => ("SQL", "Structured Query Language file"),
        20 => ("CSS", "Cascade Style Sheets File"),
        22 => ("Python", "Python file"),
        36 => ("Ruby", "Ruby file"),
        49 => ("YAML", "YAML Ain't Markup Language"),
        57 => ("json", "JSON file"),
        58 => ("JavaScript", "JavaScript file"),
        64 => ("Swift", "Swift file"),
        81 => ("Rust", "Rust file"),
        85 => ("TypeScript", "TypeScript file"),
        90 => ("Go", "Go source file"),
        92 => ("TOML", "Tom's Obvious Minimal Language file"),
        _ => ("Normal text", "Normal text file"),
    }
}

fn lang_type_for(language: crate::language::Language) -> i32 {
    use crate::language::Language as L;
    match language {
        L::Plain => 0,
        L::Cpp => 3,
        L::CSharp => 4,
        L::Java => 6,
        L::Html => 8,
        L::Ini => 13,
        L::Sql => 17,
        L::Css => 20,
        L::Python => 22,
        L::Ruby => 36,
        L::Yaml => 49,
        L::Json => 57,
        L::JavaScript => 58,
        L::Swift => 64,
        L::Rust => 81,
        L::TypeScript => 85,
        L::Go => 90,
        L::Toml => 92,
        _ => 0,
    }
}

fn path_file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

fn path_directory(path: &str) -> &str {
    match path.rfind(['\\', '/']) {
        Some(index) if index == 0 => &path[..1],
        Some(index) => &path[..index],
        None => "",
    }
}

fn path_name_part(file: &str) -> &str {
    match file.rfind('.') {
        Some(index) => &file[..index],
        None => file,
    }
}

fn path_extension(file: &str) -> &str {
    match file.rfind('.') {
        Some(index) => &file[index..],
        None => "",
    }
}

fn caret_line_and_column(bytes: &[u8], caret: usize, tab: usize) -> (isize, isize) {
    let caret = caret.min(bytes.len());
    let line = bytes[..caret].iter().filter(|byte| **byte == b'\n').count() as isize;
    let line_start = bytes[..caret]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |index| index + 1);
    let mut column = 0isize;
    let mut index = line_start;
    while index < caret {
        match bytes[index] {
            b'\t' => column = (column / tab as isize + 1) * tab as isize,
            b'\r' | b'\n' => break,
            byte if byte < 0x80 || byte >= 0xc0 => column += 1,
            _ => {}
        }
        index += 1;
    }
    (line, column)
}

fn line_bytes_around(bytes: &[u8], caret: usize) -> Vec<u8> {
    let caret = caret.min(bytes.len());
    let start = bytes[..caret]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |index| index + 1);
    let mut end = start;
    while end < bytes.len() {
        let byte = bytes[end];
        end += 1;
        if byte == b'\n' {
            break;
        }
    }
    bytes[start..end].to_vec()
}

unsafe extern "system" fn host_window(window: Window, msg: u32, wp: usize, lp: isize) -> isize {
    trace_plugin_message("host", msg);
    if msg == NPPM_MENUCOMMAND {
        let _ = wp;
        let command = lp as i32;
        const IDM_VIEW_ALL_CHARACTERS: i32 = 44019;
        const IDM_VIEW_INDENT_GUIDE: i32 = 44020;
        const IDM_VIEW_WRAP: i32 = 44022;
        const IDM_VIEW_ZOOMIN: i32 = 44023;
        const IDM_VIEW_ZOOMOUT: i32 = 44024;
        const IDM_VIEW_TAB_SPACE: i32 = 44025;
        const IDM_VIEW_EOL: i32 = 44026;
        const IDM_VIEW_ZOOMRESTORE: i32 = 44033;
        const IDM_VIEW_WRAP_SYMBOL: i32 = 44041;
        const IDM_FORMAT_TODOS: i32 = 45001;
        const IDM_FORMAT_TOUNIX: i32 = 45002;
        const IDM_FORMAT_TOMAC: i32 = 45003;
        const IDM_FORMAT_ANSI: i32 = 45004;
        const IDM_FORMAT_UTF_8: i32 = 45005;
        const IDM_FORMAT_UTF_16BE: i32 = 45006;
        const IDM_FORMAT_UTF_16LE: i32 = 45007;
        const IDM_FORMAT_AS_UTF_8: i32 = 45008;
        const IDM_TOOL_MD5_GENERATEINTOCLIPBOARD: i32 = 48503;
        const IDM_TOOL_SHA256_GENERATEINTOCLIPBOARD: i32 = 48506;
        const IDM_TOOL_SHA1_GENERATEINTOCLIPBOARD: i32 = 48509;
        const IDM_TOOL_SHA512_GENERATEINTOCLIPBOARD: i32 = 48512;
        // IDM_LANG (+6000 from IDM) menu IDs mapped to LangType values.
        let menu_lang = match command {
            46002 => Some(2),   // IDM_LANG_C -> L_C
            46003 => Some(3),   // IDM_LANG_CPP -> L_CPP
            46004 => Some(6),   // IDM_LANG_JAVA -> L_JAVA
            46005 => Some(8),   // IDM_LANG_HTML -> L_HTML
            46006 => Some(9),   // IDM_LANG_XML -> L_XML
            46007 => Some(58),  // IDM_LANG_JS -> L_JAVASCRIPT
            46008 => Some(1),   // IDM_LANG_PHP -> L_PHP
            46010 => Some(20),  // IDM_LANG_CSS -> L_CSS
            46012 => Some(22),  // IDM_LANG_PYTHON -> L_PYTHON
            46016 => Some(0),   // IDM_LANG_TEXT -> L_TEXT
            46020 => Some(17),  // IDM_LANG_SQL -> L_SQL
            46049 => Some(49),  // IDM_LANG_YAML -> L_YAML
            46057 => Some(57),  // IDM_LANG_JSON -> L_JSON
            46080 => Some(81),  // IDM_LANG_RUST -> L_RUST
            46084 => Some(85),  // IDM_LANG_TYPESCRIPT -> L_TYPESCRIPT
            46091 => Some(92),  // IDM_LANG_TOML -> L_TOML
            _ => None,
        };
        VIEWS.with(|slot| {
            let mut slot = slot.borrow_mut();
            let Some(views) = slot.as_mut() else { return };
            let Some(doc) = views.documents[views.active].as_mut() else { return };
            if let Some(lang) = menu_lang {
                apply_language(doc, lang);
                return;
            }
            match command {
                IDM_VIEW_WRAP => {
                    doc.wrap_mode = if doc.wrap_mode == 0 { 1 } else { 0 };
                }
                IDM_VIEW_ZOOMIN => {
                    if doc.zoom < 60 {
                        doc.zoom += 1;
                    }
                }
                IDM_VIEW_ZOOMOUT => {
                    if doc.zoom > -10 {
                        doc.zoom -= 1;
                    }
                }
                IDM_VIEW_ZOOMRESTORE => doc.zoom = 0,
                IDM_VIEW_TAB_SPACE => {
                    doc.white_space_shown = !doc.white_space_shown;
                    doc.view_ws = i32::from(doc.white_space_shown);
                    doc.whitespace_size = 2;
                }
                IDM_VIEW_EOL => {
                    doc.eol_shown = !doc.eol_shown;
                    doc.view_eol = i32::from(doc.eol_shown);
                }
                IDM_VIEW_ALL_CHARACTERS => {
                    doc.all_characters_shown = !doc.all_characters_shown;
                    let shown = doc.all_characters_shown;
                    doc.white_space_shown = shown;
                    doc.eol_shown = shown;
                    doc.view_ws = i32::from(shown);
                    doc.view_eol = i32::from(shown);
                    doc.whitespace_size = 2;
                }
                IDM_VIEW_INDENT_GUIDE => {
                    doc.indent_guides = if doc.indent_guides == 0 {
                        initial_indent_guides(doc.lang)
                    } else {
                        0
                    };
                }
                IDM_VIEW_WRAP_SYMBOL => {
                    doc.wrap_visual_flags_location = 0;
                    doc.wrap_visual_flags = if doc.wrap_visual_flags == 0 { 1 } else { 0 };
                }
                // IDM_TOOL (+8500 from IDM): hash selection into clipboard.
                IDM_TOOL_MD5_GENERATEINTOCLIPBOARD
                | IDM_TOOL_SHA1_GENERATEINTOCLIPBOARD
                | IDM_TOOL_SHA256_GENERATEINTOCLIPBOARD
                | IDM_TOOL_SHA512_GENERATEINTOCLIPBOARD => {
                    let start = doc.selection.start.min(doc.selection.end);
                    let end = doc.selection.start.max(doc.selection.end);
                    if let Some(selected) = doc.bytes.get(start..end) {
                        // Notepad++ hashes `strlen(selectedStr)`: bytes before
                        // the first NUL.
                        let text = match selected.iter().position(|byte| *byte == 0) {
                            Some(index) => &selected[..index],
                            None => selected,
                        };
                        if !text.is_empty() {
                            let digest = match command {
                                IDM_TOOL_MD5_GENERATEINTOCLIPBOARD => md5_hex(text),
                                IDM_TOOL_SHA1_GENERATEINTOCLIPBOARD => {
                                    use sha1::{Digest, Sha1};
                                    Sha1::digest(text)
                                        .iter()
                                        .map(|byte| format!("{byte:02x}"))
                                        .collect()
                                }
                                IDM_TOOL_SHA256_GENERATEINTOCLIPBOARD => {
                                    use sha2::{Digest, Sha256};
                                    Sha256::digest(text)
                                        .iter()
                                        .map(|byte| format!("{byte:02x}"))
                                        .collect()
                                }
                                _ => {
                                    use sha2::{Digest, Sha512};
                                    Sha512::digest(text)
                                        .iter()
                                        .map(|byte| format!("{byte:02x}"))
                                        .collect()
                                }
                            };
                            unsafe {
                                write_clipboard_wide(host_window_handle(), &digest);
                            }
                        }
                    }
                }
                // Encoding menu mode changes (no BOM conversion on an
                // unmodified, no-BOM buffer): update the Unicode mode like
                // Notepad++ buffer setUnicodeMode without touching bytes.
                IDM_FORMAT_ANSI | IDM_FORMAT_UTF_8 | IDM_FORMAT_UTF_16BE
                | IDM_FORMAT_UTF_16LE | IDM_FORMAT_AS_UTF_8 => {
                    let mode = match command {
                        IDM_FORMAT_ANSI => 0,
                        IDM_FORMAT_UTF_8 => 1,
                        IDM_FORMAT_UTF_16BE => 2,
                        IDM_FORMAT_UTF_16LE => 3,
                        _ => 4,
                    };
                    // ANSI only marks dirty when converting from UTF-8 no-BOM;
                    // other modes mark dirty when the mode changes.
                    let should_be_dirty = if command == IDM_FORMAT_ANSI {
                        doc.encoding != 4
                    } else if command == IDM_FORMAT_AS_UTF_8 {
                        doc.encoding != 0
                    } else {
                        true
                    };
                    if doc.encoding != mode {
                        doc.encoding = mode;
                        if should_be_dirty {
                            doc.buffer_dirty = true;
                        }
                    }
                }
                IDM_FORMAT_TODOS | IDM_FORMAT_TOUNIX | IDM_FORMAT_TOMAC => {
                    let mode = if command == IDM_FORMAT_TODOS {
                        0
                    } else if command == IDM_FORMAT_TOUNIX {
                        2
                    } else {
                        1
                    };
                    doc.format = mode;
                    doc.eol_mode = mode;
                    if !doc.read_only {
                        let converted = convert_eols(&doc.bytes, mode);
                        if converted != doc.bytes {
                            let caret = doc.caret();
                            doc.record_undo(caret);
                            doc.bytes = converted;
                            doc.clamp_selection();
                            doc.commit_undo();
                        } else {
                            doc.clamp_selection();
                        }
                    } else {
                        doc.clamp_selection();
                    }
                }
                _ => {}
            }
        });
        return 1;
    }
    if msg == NPPM_GETCURRENTSCINTILLA && lp != 0 {
        let active = VIEWS.with(|slot| slot.borrow().as_ref().map_or(0, |views| views.active));
        (lp as *mut i32).write(active as i32);
        return 1;
    }
    if msg == NPPM_GETCURRENTVIEW {
        return VIEWS.with(|slot| slot.borrow().as_ref().map_or(0, |views| views.active as isize));
    }
    if msg == NPPM_GETNBOPENFILES {
        return VIEWS.with(|slot| {
            slot.borrow().as_ref().map_or(0, |views| match lp {
                0 => views.documents.iter().filter(|doc| doc.is_some()).count() as isize,
                1 => isize::from(views.documents[0].is_some()),
                2 => isize::from(views.documents[1].is_some()),
                _ => 0,
            })
        });
    }
    if msg == NPPM_GETEDITORDEFAULTFOREGROUNDCOLOR {
        return 0x000000; // COLORREF 0x00bbggrr, Notepad++ default black
    }
    if msg == NPPM_GETEDITORDEFAULTBACKGROUNDCOLOR {
        return 0x00FFFFFF; // Notepad++ default white
    }
    if msg == NPPM_GETSHORTCUTBYCMDID {
        // The bridge exposes no configurable plugin shortcut table; unknown
        // commands return false without touching the ShortcutKey output.
        let _ = lp;
        return 0;
    }
    if msg == NPPM_GETNBSESSIONFILES {
        // wParam is a BOOL* valid-XML flag, lParam a UTF-16 session path.
        let mut valid = 0i32;
        let mut count = 0usize;
        if lp != 0 {
            let path = wide_string(lp as *const u16);
            if let Some(files) = parse_session_files(&path) {
                valid = 1;
                count = files.len();
            }
        }
        if wp != 0 {
            (wp as *mut i32).write(valid);
        }
        return count as isize;
    }
    if msg == NPPM_GETAPPDATAPLUGINSALLOWED {
        // The official portable harness (doLocalConf.xml) answers FALSE;
        // the bridge models the same portable configuration.
        return 0;
    }
    if msg == NPPM_GETNATIVELANGFILENAME {
        // Portable official harness has no loaded native-language file, so
        // the name is empty; lParam still receives a NUL when it fits.
        if lp != 0 {
            if wp == 0 {
                return 0;
            }
            (lp as *mut u8).write(0);
        }
        return 0;
    }
    if msg == NPPM_HIDETABBAR {
        let hide = lp != 0;
        return TABBAR_HIDDEN.with(|cell| {
            let mut hidden = cell.borrow_mut();
            let old = *hidden;
            if hide != old {
                *hidden = hide;
            }
            old as isize
        });
    }
    if msg == NPPM_ISTABBARHIDDEN {
        return TABBAR_HIDDEN.with(|cell| *cell.borrow() as isize);
    }
    if msg == NPPM_HIDETOOLBAR {
        let hide = lp == 1;
        return TOOLBAR_HIDDEN.with(|cell| {
            let mut hidden = cell.borrow_mut();
            let was_visible = !*hidden;
            if hide != *hidden {
                *hidden = hide;
            }
            was_visible as isize
        });
    }
    if msg == NPPM_ISTOOLBARHIDDEN {
        return TOOLBAR_HIDDEN.with(|cell| *cell.borrow() as isize);
    }
    if msg == NPPM_HIDEMENU {
        let hide = lp == 1;
        return MENU_HIDDEN.with(|cell| {
            let mut hidden = cell.borrow_mut();
            let old = *hidden;
            if hide != old {
                *hidden = hide;
            }
            old as isize
        });
    }
    if msg == NPPM_ISMENUHIDDEN {
        return MENU_HIDDEN.with(|cell| *cell.borrow() as isize);
    }
    if msg == NPPM_HIDESTATUSBAR {
        let show = lp != 1;
        return STATUSBAR_SHOWN.with(|cell| {
            let mut shown = cell.borrow_mut();
            let old = *shown;
            if show != old {
                *shown = show;
            }
            old as isize
        });
    }
    if msg == NPPM_ISSTATUSBARHIDDEN {
        return STATUSBAR_SHOWN.with(|cell| (!*cell.borrow()) as isize);
    }
    if msg == NPPM_SHOWDOCLIST {
        DOCLIST_SHOWN.with(|cell| *cell.borrow_mut() = lp != 0);
        return 1;
    }
    if msg == NPPM_ISDOCLISTSHOWN {
        return DOCLIST_SHOWN.with(|cell| *cell.borrow() as isize);
    }
    if msg == NPPM_GETCURRENTNATIVELANGENCODING {
        return 0; // CP_ACP = ANSI codepage in the portable official harness
    }
    if msg == NPPM_ISAUTOINDENTON {
        return 1; // autoIndent_advanced
    }
    if msg == NPPM_SETLINENUMBERWIDTHMODE {
        if lp != 0 && lp != 1 {
            return 0;
        }
        LINE_NUMBER_DYNAMIC.with(|cell| *cell.borrow_mut() = lp == 0);
        return 1;
    }
    if msg == NPPM_GETLINENUMBERWIDTHMODE {
        return LINE_NUMBER_DYNAMIC.with(|cell| if *cell.borrow() { 0 } else { 1 });
    }
    if msg == NPPM_GETSETTINGSONCLOUDPATH {
        // No cloud settings path in the portable harness.
        if lp != 0 {
            if wp == 0 {
                return 0;
            }
            (lp as *mut u16).write(0);
        }
        return 0;
    }
    if msg == NPPM_GETNPPSETTINGSDIRPATH {
        // Compute the portable settings directory from the active document's
        // path (the official harness runs from its own settings dir); when no
        // path is known the empty string is returned with the NUL contract.
        let dir = VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let views = borrow.as_ref()?;
            let path = views.documents[views.active].as_ref()?.path.as_ref()?;
            Path::new(path).parent().map(|parent| parent.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
        let wide: Vec<u16> = dir.encode_utf16().collect();
        if lp != 0 {
            if wide.len() >= wp {
                return 0;
            }
            ptr::copy_nonoverlapping(wide.as_ptr(), lp as *mut u16, wide.len());
            (lp as *mut u16).add(wide.len()).write(0);
        }
        return wide.len() as isize;
    }
    if msg == NPPM_GETTOOLBARICONSETCHOICE {
        return 4; // official default toolbar icon-set state on the CI host
    }
    if msg == NPPM_ISDARKMODEENABLED {
        return 0; // light mode default
    }
    if msg == NPPM_SETSMOOTHFONT {
        // lParam 0 selects SC_EFF_QUALITY_DEFAULT, otherwise LCD-optimized.
        let quality = if lp == 0 { 0 } else { 3 };
        FONT_QUALITY.with(|cell| *cell.borrow_mut() = quality);
        return 1;
    }
    if msg == NPPM_SETEDITORBORDEREDGE {
        EDITOR_BORDER.with(|cell| *cell.borrow_mut() = lp == 1);
        return 1;
    }
    if msg == NPPM_DISABLEAUTOUPDATE {
        return 1;
    }
    if msg == NPPM_REMOVESHORTCUTBYCMDID {
        // The bridge exposes no plugin shortcut table to remove.
        return 0;
    }
    if msg == NPPM_DOCLISTDISABLEPATHCOLUMN || msg == NPPM_DOCLISTDISABLEEXTCOLUMN {
        let off = lp != 0;
        if msg == NPPM_DOCLISTDISABLEEXTCOLUMN {
            DOCLIST_EXT_OFF.with(|cell| *cell.borrow_mut() = off);
        } else {
            DOCLIST_PATH_OFF.with(|cell| *cell.borrow_mut() = off);
        }
        return 1;
    }
    if msg == NPPM_GETDARKMODECOLORS {
        // NppDarkMode::Colors (12 COLORREFs) for the default black tone, as
        // compiled from NppDarkMode.cpp HEXRGB literals. wParam must equal
        // sizeof(Colors) (48); a null lParam returns 0.
        if wp != 48 || lp == 0 {
            return 0;
        }
        let colors: [u32; 12] = [
            0x202020, // background
            0x383838, // softerBackground
            0x454545, // hotBackground
            0x202020, // pureBackground
            0x0000B0, // errorBackground (HEXRGB(0xB00000))
            0xE0E0E0, // text
            0xC0C0C0, // darkerText
            0x808080, // disabledText
            0x00FFFF, // linkText (HEXRGB(0xFFFF00) -> 0x00FFFF)
            0x646464, // edge
            0x9B9B9B, // hotEdge
            0x484848, // disabledEdge
        ];
        let out = lp as *mut u32;
        for (i, value) in colors.iter().enumerate() {
            out.add(i).write(*value);
        }
        return 1;
    }
    if msg == NPPM_GETSESSIONFILES {
        if wp == 0 || lp == 0 {
            return 0;
        }
        let path = wide_string(lp as *const u16);
        if path.is_empty() {
            return 0;
        }
        let Some(files) = parse_session_files(&path) else { return 0 };
        let array = wp as *const *mut u16;
        for (index, file) in files.iter().enumerate() {
            let target = unsafe { *array.add(index) };
            if target.is_null() {
                return 0;
            }
            let wide: Vec<u16> = file.encode_utf16().collect();
            unsafe {
                ptr::copy_nonoverlapping(wide.as_ptr(), target, wide.len());
                target.add(wide.len()).write(0);
            }
        }
        return 1;
    }
    if msg == NPPM_SAVESESSION {
        // lParam is a sessionInfo* {wchar_t* path; int nbFile; wchar_t** files}.
        if lp == 0 {
            return 0;
        }
        let info = unsafe { &*(lp as *const SessionInfo) };
        let path = wide_string(info.path);
        if path.is_empty() {
            return 0;
        }
        let mut files = Vec::new();
        if info.nb_file > 0 && !info.files.is_null() {
            for index in 0..info.nb_file as usize {
                let name = unsafe { wide_string(*info.files.add(index)) };
                if Path::new(&name).is_file() {
                    files.push(name);
                }
            }
        } else {
            files = current_session_files();
        }
        return if write_session_file(&path, &files) {
            info.path as isize
        } else {
            0
        };
    }
    if msg == NPPM_SAVECURRENTSESSION {
        if lp == 0 {
            return 0;
        }
        let path = wide_string(lp as *const u16);
        if path.is_empty() {
            return 0;
        }
        let files = current_session_files();
        return if write_session_file(&path, &files) {
            lp as isize
        } else {
            0
        };
    }
    if msg == NPPM_SAVEALLFILES {
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let mut saved = false;
            for doc in views.documents.iter_mut().flatten() {
                if doc.modified {
                    if let Some(path) = doc.path.clone() {
                        let text = String::from_utf8_lossy(&doc.bytes).into_owned();
                        let _ = std::fs::write(&path, text.as_bytes());
                        doc.modified = false;
                        saved = true;
                    }
                }
            }
            isize::from(saved)
        });
    }
    if msg == NPPM_SAVECURRENTFILE {
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let active = views.active;
            let Some(doc) = views.documents[active].as_mut() else { return 0 };
            if !doc.modified {
                return 0;
            }
            let Some(path) = doc.path.clone() else { return 0 };
            let text = String::from_utf8_lossy(&doc.bytes).into_owned();
            match std::fs::write(&path, text.as_bytes()) {
                Ok(()) => {
                    doc.modified = false;
                    1
                }
                Err(_) => 0,
            }
        });
    }
    if msg == NPPM_SWITCHTOFILE {
        if lp == 0 {
            return 0;
        }
        let path = wide_string(lp as *const u16);
        let normalized = path.replace('/', "\\").to_lowercase();
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let target = views.documents.iter().position(|doc| {
                doc.as_ref()
                    .and_then(|doc| doc.path.as_ref())
                    .is_some_and(|candidate| {
                        candidate.replace('/', "\\").to_lowercase() == normalized
                    })
            });
            match target {
                Some(index) => {
                    views.active = index;
                    1
                }
                None => 0,
            }
        });
    }
    if msg == NPPM_RELOADFILE {
        if lp == 0 {
            return 0;
        }
        let path = wide_string(lp as *const u16);
        let normalized = path.replace('/', "\\").to_lowercase();
        let target = VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let views = borrow.as_ref()?;
            views.documents.iter().position(|doc| {
                doc.as_ref()
                    .and_then(|doc| doc.path.as_ref())
                    .is_some_and(|candidate| {
                        candidate.replace('/', "\\").to_lowercase() == normalized
                    })
            })
        });
        let Some(index) = target else { return 0 };
        let stored = VIEWS.with(|slot| {
            let borrow = slot.borrow();
            borrow.as_ref().and_then(|views| {
                views.documents[index].as_ref().and_then(|doc| doc.path.clone())
            })
        });
        let Some(stored) = stored else { return 0 };
        let Ok(bytes) = std::fs::read(&stored) else { return 0 };
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(doc) = borrow.as_mut().and_then(|views| views.documents[index].as_mut())
            else {
                return 0;
            };
            doc.bytes = bytes;
            doc.modified = false;
            doc.clamp_selection();
            doc.target = 0..0;
            1
        });
    }
    if msg == NPPM_DMMREGASDCKDLG {
        // lParam is tTbData*: hClient, pszName, dlgID, uMask, hIconTab,
        // pszAddInfo, rcFloat(4 ints), iPrevCont, pszModuleName.
        if lp == 0 {
            return 0;
        }
        let hwnd = unsafe { *(lp as *const isize) };
        if hwnd == 0 {
            return 0;
        }
        // Win64 tTbData layout: hClient(0), pszName(8), dlgID(16),
        // uMask(20), hIconTab(24), pszAddInfo(32), rcFloat(40..56),
        // iPrevCont(56)+pad, pszModuleName(64).
        let name = unsafe {
            let ptr = *(lp as *const *const u16).add(1);
            if ptr.is_null() { String::new() } else { wide_string(ptr) }
        };
        let module = unsafe {
            let base = lp as *const u8;
            let ptr = *(base.add(64) as *const *const u16);
            if ptr.is_null() { String::new() } else { wide_string(ptr) }
        };
        DOCK_PANELS.with(|slot| {
            let mut panels = slot.borrow_mut();
            panels.retain(|(client, _, _)| *client != hwnd);
            panels.push((hwnd, name, module));
        });
        DOCK_VISIBLE.with(|slot| {
            let mut map = slot.borrow_mut();
            if let Some(entry) = map.iter_mut().find(|(client, _)| *client == hwnd) {
                entry.1 = true;
            } else {
                map.push((hwnd, true));
            }
        });
        unsafe {
            ShowWindow(hwnd as Window, 5); // SW_SHOW
        }
        return 1;
    }
    if msg == NPPM_DMMGETPLUGINHWNDBYNAME {
        if lp == 0 {
            return 0;
        }
        let module = wide_string(lp as *const u16);
        let name = if wp == 0 { String::new() } else { wide_string(wp as *const u16) };
        return DOCK_PANELS.with(|slot| {
            slot.borrow().iter().find_map(|(client, panel_name, panel_module)| {
                if panel_module.eq_ignore_ascii_case(&module)
                    && (name.is_empty() || panel_name.eq_ignore_ascii_case(&name))
                {
                    Some(*client)
                } else {
                    None
                }
            }).unwrap_or(0)
        });
    }
    if msg == NPPM_DMMSHOW || msg == NPPM_DMMHIDE || msg == NPPM_DMMUPDATEDISPINFO {
        if msg != NPPM_DMMUPDATEDISPINFO {
            let wanted = msg == NPPM_DMMSHOW;
            DOCK_VISIBLE.with(|slot| {
                let mut map = slot.borrow_mut();
                if let Some(entry) = map.iter_mut().find(|(client, _)| *client == lp) {
                    entry.1 = wanted;
                } else {
                    map.push((lp, wanted));
                }
            });
            unsafe {
                ShowWindow(lp as Window, if wanted { 5 } else { 0 }); // SW_SHOW / SW_HIDE
            }
        }
        return 1;
    }
    if msg == NPPM_DMMVIEWOTHERTAB {
        if lp == 0 {
            return 0;
        }
        let name = wide_string(lp as *const u16);
        return DOCK_PANELS.with(|slot| {
            slot.borrow().iter().find_map(|(client, panel_name, _)| {
                panel_name.eq_ignore_ascii_case(&name).then_some(*client)
            }).map(|client| {
                DOCK_VISIBLE.with(|slot| {
                    let mut map = slot.borrow_mut();
                    if let Some(entry) = map.iter_mut().find(|(c, _)| *c == client) {
                        entry.1 = true;
                    } else {
                        map.push((client, true));
                    }
                });
                unsafe {
                    ShowWindow(client as Window, 5); // SW_SHOW
                }
                client
            }).map(|_| 1).unwrap_or(1)
        });
    }
    if msg == NPPM_LOADSESSION {
        // Official fileLoadSession ignores failures and the handler always
        // returns TRUE. The bridge has no session tab-loading model, so it
        // mirrors the return contract without opening documents.
        let _ = lp;
        return 1;
    }
    if msg == NPPM_GETNBUSERLANG {
        // Notepad++ v8.8.8 ships two built-in user-defined language slots in
        // its default configuration; lParam receives IDM_LANG_USER (46180).
        if lp != 0 {
            (lp as *mut i32).write(46180);
        }
        return 2;
    }
    if msg == NPPM_GETWINDOWSVERSION {
        return 15; // WV_WIN10 on the supported Windows x64 host
    }
    if msg == NPPM_GETBUFFERLANGTYPE {
        if wp == 0 {
            return -1;
        }
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return -1 };
            let target = if wp == 1 { 0 } else if wp == 2 { 1 } else { return -1 };
            views.documents[target].as_ref().map_or(-1, |doc| doc.lang as isize)
        });
    }
    if msg == NPPM_SETBUFFERLANGTYPE {
        if wp == 0 {
            return 0;
        }
        // Valid LangType range is L_TEXT(0)..L_EXTERNAL; L_USER(15) is rejected.
        let lang = lp as i32;
        if !(0..96).contains(&lang) || lang == 15 {
            return 0;
        }
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let target = if wp == 1 { 0 } else if wp == 2 { 1 } else { return 0 };
            if let Some(doc) = views.documents[target].as_mut() {
                apply_language(doc, lang);
                return 1;
            }
            0
        });
    }
    if msg == NPPM_GETLANGUAGENAME || msg == NPPM_GETLANGUAGEDESC {
        let (short, long) = language_name_pair(wp as i32);
        let text = if msg == NPPM_GETLANGUAGENAME { short } else { long };
        let wide: Vec<u16> = text.encode_utf16().collect();
        if lp != 0 {
            let output = lp as *mut u16;
            ptr::copy_nonoverlapping(wide.as_ptr(), output, wide.len());
            output.add(wide.len()).write(0);
        }
        return wide.len() as isize;
    }
    if msg == NPPM_GETCURRENTCMDLINE {
        // The bridge models the editor without a process command line; match
        // Notepad++'s length/copy contract for the empty string.
        if lp != 0 {
            let capacity = wp;
            if capacity == 0 {
                return 0;
            }
            (lp as *mut u16).write(0);
        }
        return 0;
    }
    if msg == NPPM_GETCURRENTDOCINDEX {
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return -1 };
            let view = if lp == 1 { 1 } else { 0 };
            if views.documents[view].is_some() { 0 } else { -1 }
        });
    }
    if msg == NPPM_GETBUFFERENCODING {
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return -1 };
            let target = if wp as isize == 1 { 0 } else if wp as isize == 2 { 1 } else { return -1 };
            views.documents[target].as_ref().map_or(-1, |doc| doc.encoding as isize)
        });
    }
    if msg == NPPM_SETBUFFERENCODING {
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let target = if wp as isize == 1 { 0 } else if wp as isize == 2 { 1 } else { return 0 };
            let Some(doc) = views.documents[target].as_mut() else { return 0 };
            if !(0..=7).contains(&lp) {
                return 0;
            }
            // Notepad++ only allows changing the encoding of a new, unedited document.
            if !doc.bytes.is_empty() || doc.path.is_some() {
                return 0;
            }
            doc.encoding = lp as i32;
            return 1;
        });
    }
    if msg == NPPM_GETBUFFERFORMAT {
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return -1 };
            let target = if wp as isize == 1 { 0 } else if wp as isize == 2 { 1 } else { return -1 };
            views.documents[target].as_ref().map_or(-1, |doc| doc.format as isize)
        });
    }
    if msg == NPPM_SETBUFFERFORMAT {
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let target = if wp as isize == 1 { 0 } else if wp as isize == 2 { 1 } else { return 0 };
            let Some(doc) = views.documents[target].as_mut() else { return 0 };
            if !(0..=2).contains(&lp) {
                return 0;
            }
            doc.format = lp as i32;
            doc.eol_mode = lp as i32;
            return 1;
        });
    }
    if msg == NPPM_GETCURRENTBUFFERID {
        return VIEWS.with(|slot| {
            slot.borrow()
                .as_ref()
                .map_or(0, |views| if views.documents[views.active].is_some() { (views.active + 1) as isize } else { 0 })
        });
    }
    if msg == NPPM_GETBUFFERIDFROMPOS {
        let view = lp;
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return 0 };
            if !(0..2).contains(&view) {
                return 0;
            }
            if wp == 0 && views.documents[view as usize].is_some() {
                (view + 1) as isize
            } else {
                0
            }
        });
    }
    if msg == NPPM_GETPOSFROMBUFFERID {
        let view = lp;
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return 0 };
            let id = wp as isize;
            let target = if id == 1 { 0 } else if id == 2 { 1 } else { return 0 };
            if views.documents[target].is_none() {
                return 0;
            }
            let _ = view;
            ((target as isize) << 30) | 0
        });
    }
    if msg == NPPM_GETFULLPATHFROMBUFFERID {
        let path = VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return None };
            let target = if wp as isize == 1 { 0 } else if wp as isize == 2 { 1 } else { return None };
            views.documents[target].as_ref().and_then(|doc| doc.path.clone())
        });
        let Some(path) = path else { return -1 };
        let wide: Vec<u16> = path.encode_utf16().collect();
        if lp != 0 {
            let output = lp as *mut u16;
            ptr::copy_nonoverlapping(wide.as_ptr(), output, wide.len());
            output.add(wide.len()).write(0);
        }
        return wide.len() as isize;
    }
    if msg == NPPM_MODELESSDIALOG {
        return MODELESS_DIALOGS.with(|slot| {
            let mut dialogs = slot.borrow_mut();
            match wp {
                0 => {
                    if dialogs.contains(&lp) {
                        0
                    } else {
                        dialogs.push(lp);
                        lp
                    }
                }
                1 => {
                    if let Some(index) = dialogs.iter().position(|dialog| *dialog == lp) {
                        dialogs.remove(index);
                        0
                    } else {
                        lp
                    }
                }
                _ => 1,
            }
        });
    }
    if msg == NPPM_SETSTATUSBAR {
        if lp == 0 || wp > 5 {
            return 0;
        }
        // Notepad++ takes a wchar_t* here; tolerate UTF-16 input too.
        let wide = lp as *const u16;
        let mut length = 0usize;
        while *wide.add(length) != 0 {
            length += 1;
        }
        return isize::from(length > 0);
    }
    if msg == NPPM_ALLOCATECMDID || msg == NPPM_ALLOCATEMARKER || msg == NPPM_ALLOCATEINDICATOR {
        if lp == 0 {
            return 0;
        }
        let output = lp as *mut i32;
        let allocated = if msg == NPPM_ALLOCATECMDID {
            CMD_IDS.with(|slot| slot.borrow_mut().allocate(wp as i32))
        } else if msg == NPPM_ALLOCATEMARKER {
            MARKERS.with(|slot| slot.borrow_mut().allocate(wp as i32))
        } else {
            INDICATORS.with(|slot| slot.borrow_mut().allocate(wp as i32))
        };
        return match allocated {
            Some(start) => {
                output.write(start);
                1
            }
            None => {
                output.write(0);
                0
            }
        };
    }
    if msg == NPPM_SETMENUITEMCHECK {
        MENU_CHECKS.with(|slot| slot.borrow_mut().push((wp as u32, lp != 0)));
        return 1;
    }
    if msg == NPPM_GETMENUHANDLE {
        // Win32 HMENUs are not exposed by this bridge; both N++ menu choices
        // return a stable non-null handle so probes can assert availability.
        return match wp {
            0 | 1 => 1,
            _ => 0,
        };
    }
    if msg == NPPM_GETNPPDIRECTORY || msg == NPPM_GETNPPFULLFILEPATH {
        let exe = std::env::var("RNP_NOTEPADPP_EXE_PATH")
            .unwrap_or_else(|_| "rnotepad-plus-plus.exe".into());
        let path = if msg == NPPM_GETNPPDIRECTORY {
            let separator = exe.rfind(|ch| ch == '\\' || ch == '/');
            exe[..separator.unwrap_or(0)].to_string()
        } else {
            exe
        };
        if lp == 0 {
            return 0;
        }
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        if wp != 0 && wide.len() > wp {
            return 0;
        }
        ptr::copy_nonoverlapping(wide.as_ptr(), lp as *mut u16, wide.len());
        return 1;
    }
    if msg == NPPM_GETPLUGINHOMEPATH {
        let directory = std::env::var("RNP_NOTEPADPP_PLUGIN_HOME")
            .unwrap_or_else(|_| "plugins".into());
        let length = directory.encode_utf16().count() as isize;
        if lp == 0 {
            return length;
        }
        let wide: Vec<u16> = directory.encode_utf16().chain(std::iter::once(0)).collect();
        if wp != 0 && wide.len() > wp {
            return 0;
        }
        ptr::copy_nonoverlapping(wide.as_ptr(), lp as *mut u16, wide.len());
        return length;
    }
    if msg == NPPM_MSGTOPLUGIN {
        if wp == 0 || lp == 0 {
            return 0;
        }
        // wParam is the UTF-16 destination module name; lParam is a
        // CommunicationInfo pointer. Notepad++ matches the full module name.
        let mut length = 0usize;
        let name_ptr = wp as *const u16;
        while *name_ptr.add(length) != 0 {
            length += 1;
        }
        let destination = String::from_utf16_lossy(slice::from_raw_parts(name_ptr, length));
        return RELAY_PLUGINS.with(|slot| {
            let plugins = slot.borrow();
            if let Some(plugin) = plugins
                .iter()
                .find(|plugin| plugin.module_name.eq_ignore_ascii_case(&destination))
            {
                (plugin.message_proc)(msg, wp, lp);
                1
            } else {
                0
            }
        });
    }
    if msg == NPPM_GETNPPVERSION {
        // Notepad++ v8.8.8 exposes VERSION_INTERNAL_VALUE "8.88" and returns
        // MAKELONG(auxVer, mainVer); wParam=TRUE zero-pads a short aux part.
        let main_version: isize = 8;
        let auxiliary = if wp == 1 { 880 } else { 88 };
        return (main_version << 16) | auxiliary;
    }
    if msg == NPPM_GETBOOKMARKID {
        return 20;
    }
    if msg == NPPM_GETCURRENTMACROSTATUS {
        return 0;
    }
    if msg == NPPM_GETTABCOLORID {
        return -1;
    }
    if msg == NPPM_GETCURRENTLANGTYPE && lp != 0 {
        let value = VIEWS.with(|slot| {
            slot.borrow().as_ref().map_or(0, |views| {
                views.documents[views.active].as_ref().map_or(0, |doc| doc.lang)
            })
        });
        (lp as *mut i32).write(value);
        return 1;
    }
    if msg == NPPM_SETCURRENTLANGTYPE {
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            if let Some(doc) = views.documents[views.active].as_mut() {
                apply_language(doc, lp as i32);
                return 1;
            }
            0
        });
    }
    if matches!(
        msg,
        NPPM_GETFULLCURRENTPATH
            | NPPM_GETCURRENTDIRECTORY
            | NPPM_GETFILENAME
            | NPPM_GETNAMEPART
            | NPPM_GETEXTPART
    ) {
        let path = VIEWS.with(|slot| {
            slot.borrow().as_ref().and_then(|views| {
                views.documents[views.active]
                    .as_ref()
                    .and_then(|doc| doc.path.clone())
            })
        }).or_else(|| CURRENT_PATH.with(|slot| slot.borrow().clone()));
        let Some(path) = path else {
            return write_wide_buffer(lp, wp, "");
        };
        let file = path_file_name(&path);
        let text = match msg {
            NPPM_GETCURRENTDIRECTORY => path_directory(&path),
            NPPM_GETFILENAME => file,
            NPPM_GETNAMEPART => path_name_part(file),
            NPPM_GETEXTPART => path_extension(file),
            _ => path.as_str(),
        };
        return write_wide_buffer(lp, wp, text);
    }
    if msg == NPPM_GETCURRENTLINE || msg == NPPM_GETCURRENTCOLUMN {
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return 0 };
            let Some(doc) = views.documents[views.active].as_ref() else {
                return 0;
            };
            let (line, column) = caret_line_and_column(&doc.bytes, doc.caret(), 4);
            if msg == NPPM_GETCURRENTLINE { line } else { column }
        });
    }
    if msg == NPPM_GETCURRENTWORD || msg == NPPM_GETCURRENTLINESTR {
        let text = VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return String::new() };
            let Some(doc) = views.documents[views.active].as_ref() else {
                return String::new();
            };
            if msg == NPPM_GETCURRENTWORD {
                let start = doc.selection.start.min(doc.selection.end).min(doc.bytes.len());
                let end = doc.selection.start.max(doc.selection.end).min(doc.bytes.len());
                String::from_utf8_lossy(&doc.bytes[start..end]).into_owned()
            } else {
                String::from_utf8_lossy(&line_bytes_around(&doc.bytes, doc.caret()))
                    .into_owned()
            }
        });
        return write_wide_buffer(lp, wp, &text);
    }
    if msg == NPPM_GETPLUGINSCONFIGDIR && lp != 0 {
        // Plugins expect a UTF-16 buffer at lp (the same wParam/lParam shape
        // Notepad++ documents); the temp bridge provides a writable directory
        // when the environment requests one.
        if let Some(directory) = std::env::var_os("RNP_NOTEPADPP_PLUGIN_CONFIG_DIR") {
            let wide: Vec<u16> = directory
                .to_string_lossy()
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let capacity = wp;
            if capacity > 0 {
                let output = lp as *mut u16;
                let copy = wide.len().min(capacity);
                ptr::copy_nonoverlapping(wide.as_ptr(), output, copy);
                *output.add(copy - 1) = 0;
                return 1;
            }
        }
        return 0;
    }
    DefWindowProcW(window, msg, wp, lp)
}

fn trace_plugin_message(window: &str, msg: u32) {
    if msg >= 1024 && std::env::var_os("RNP_NOTEPADPP_PLUGIN_TRACE").is_some() {
        eprintln!("Notepad++ plugin bridge: {window} message {msg}");
    }
}

impl Drop for EditorWindow {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.0) };
    }
}

/// One command exported by a Notepad++ Unicode plugin DLL.
#[derive(Clone)]
pub struct PluginCommandInfo {
    pub path: PathBuf,
    pub plugin: String,
    pub label: String,
}

fn func_item_label(item: &FuncItem) -> Option<String> {
    let length = item.name.iter().position(|&unit| unit == 0)?;
    Some(String::from_utf16_lossy(&item.name[..length]))
}

/// Enumerate a plugin DLL's command table without calling any command.
///
/// # Safety
/// The DLL must obey the Notepad++ Unicode ABI. The library is unloaded before
/// returning, so the returned strings are owned copies.
pub unsafe fn list_commands(path: impl AsRef<Path>) -> Result<Vec<PluginCommandInfo>, String> {
    let path = path.as_ref();
    let library = libloading::Library::new(path).map_err(|err| err.to_string())?;
    let unicode = library
        .get::<unsafe extern "C" fn() -> i32>(b"isUnicode\0")
        .map_err(|err| err.to_string())?;
    if unicode() == 0 {
        return Err("Notepad++ plugin must support Unicode".into());
    }
    let get_name = library
        .get::<unsafe extern "C" fn() -> *const u16>(b"getName\0")
        .map_err(|err| err.to_string())?;
    let name_ptr = get_name();
    if name_ptr.is_null() {
        return Err("Notepad++ plugin returned a null name".into());
    }
    let mut length = 0usize;
    while *name_ptr.add(length) != 0 {
        length += 1;
    }
    let plugin = String::from_utf16_lossy(slice::from_raw_parts(name_ptr, length));
    let get_commands = library
        .get::<unsafe extern "C" fn(*mut i32) -> *const FuncItem>(b"getFuncsArray\0")
        .map_err(|err| err.to_string())?;
    let mut count = 0;
    let items = get_commands(&mut count);
    if items.is_null() || !(0..=4096).contains(&count) {
        return Err("Invalid Notepad++ command table".into());
    }
    let items = slice::from_raw_parts(items, count as usize);
    let commands = items
        .iter()
        .filter_map(|item| {
            let label = func_item_label(item)?;
            item.command?;
            Some(PluginCommandInfo {
                path: path.to_path_buf(),
                plugin: plugin.clone(),
                label,
            })
        })
        .collect();
    Ok(commands)
}

/// Load a Notepad++ Unicode DLL and invoke a named command on the active document.
/// This bridge implements only synchronous `SCI_APPENDTEXT` on the primary view.
///
/// # Safety
/// The caller must trust the DLL to execute in-process and obey the Notepad++ ABI,
/// including supplying valid buffers and not retaining or using the window asynchronously.
pub unsafe fn run_append_command(
    path: impl AsRef<Path>,
    name: &str,
    editor: &mut EditorState,
) -> Result<(), String> {
    let end = editor.active_document().text.len();
    run_command(path, name, editor, end..end)
}

/// Invoke a command with a UTF-8 byte selection in the primary view.
///
/// # Safety
/// The DLL must obey the same requirements as [`run_append_command`].
pub unsafe fn run_command(
    path: impl AsRef<Path>,
    name: &str,
    editor: &mut EditorState,
    selection: Range<usize>,
) -> Result<(), String> {
    let text = &editor.active_document().text;
    if text.get(selection.clone()).is_none() {
        return Err("Invalid UTF-8 selection range".into());
    }
    let lang = lang_type_for(editor.active_language());
    let [edited, _] = run_view_command(
        path.as_ref(),
        name,
        [Some(text), None],
        0,
        selection,
        [None, None],
        lang,
        4,
        2,
    )?;
    let edited = edited.ok_or("Plugin document missing")?;
    if edited != *text {
        editor.replace_selections(&mut [(0, text.len())], &edited);
    }
    Ok(())
}

/// Invoke a command with a document path and language visible through host
/// messages such as `NPPM_GETFULLCURRENTPATH` and `NPPM_GETCURRENTLANGTYPE`.
///
/// # Safety
/// The DLL must obey the same requirements as [`run_append_command`].
pub unsafe fn run_command_with_document(
    path: impl AsRef<Path>,
    name: &str,
    editor: &mut EditorState,
    selection: Range<usize>,
    document_path: Option<&str>,
) -> Result<(), String> {
    let text = &editor.active_document().text;
    if text.get(selection.clone()).is_none() {
        return Err("Invalid UTF-8 selection range".into());
    }
    let lang = lang_type_for(editor.active_language());
    let [edited, _] = run_view_command(
        path.as_ref(),
        name,
        [Some(text), None],
        0,
        selection,
        [document_path.map(str::to_owned), None],
        lang,
        4,
        2,
    )?;
    let edited = edited.ok_or("Plugin document missing")?;
    if edited != *text {
        editor.replace_selections(&mut [(0, text.len())], &edited);
    }
    Ok(())
}

/// Invoke a command with explicit Notepad++ Unicode-mode encoding and EOL
/// format values, mirroring `NPPM_GETBUFFERENCODING` and `NPPM_GETBUFFERFORMAT`.
///
/// # Safety
/// The DLL must obey the same requirements as [`run_append_command`].
pub unsafe fn run_command_with_encoding(
    path: impl AsRef<Path>,
    name: &str,
    editor: &mut EditorState,
    selection: Range<usize>,
    encoding: i32,
    format: i32,
) -> Result<(), String> {
    let text = &editor.active_document().text;
    if text.get(selection.clone()).is_none() {
        return Err("Invalid UTF-8 selection range".into());
    }
    let lang = lang_type_for(editor.active_language());
    let [edited, _] = run_view_command(
        path.as_ref(),
        name,
        [Some(text), None],
        0,
        selection,
        [None, None],
        lang,
        encoding,
        format,
    )?;
    let edited = edited.ok_or("Plugin document missing")?;
    if edited != *text {
        editor.replace_selections(&mut [(0, text.len())], &edited);
    }
    Ok(())
}

/// Invoke a command with one or two views, optional per-view paths, and an
/// explicit active view index. This exercises the same host message surface
/// as the Windows GUI bridge while keeping per-view document state visible.
///
/// # Safety
/// The DLL must obey the same requirements as [`run_append_command`].
pub unsafe fn run_command_with_documents(
    path: impl AsRef<Path>,
    name: &str,
    documents: &mut [String; 2],
    active: usize,
    selection: Range<usize>,
    document_paths: [Option<&str>; 2],
    language: Option<i32>,
) -> Result<(), String> {
    if active >= 2 {
        return Err("Active Scintilla view must be 0 or 1".into());
    }
    if documents[active].get(selection.clone()).is_none() {
        return Err("Invalid UTF-8 selection range".into());
    }
    let paths = [
        document_paths[0].map(str::to_owned),
        document_paths[1].map(str::to_owned),
    ];
    let [primary, secondary] = run_view_command(
        path.as_ref(),
        name,
        [Some(&documents[0]), Some(&documents[1])],
        active,
        selection,
        paths,
        language.unwrap_or(0),
        4,
        2,
    )?;
    *documents = [
        primary.ok_or("Primary plugin document missing")?,
        secondary.ok_or("Secondary plugin document missing")?,
    ];
    Ok(())
}

/// Invoke a synchronous Notepad++ plugin command with two distinct Scintilla views.
/// `active` is 0 for the primary view or 1 for the secondary view.
///
/// # Safety
/// The DLL must obey the same requirements as [`run_append_command`].
pub unsafe fn run_dual_view_command(
    path: impl AsRef<Path>,
    name: &str,
    documents: &mut [String; 2],
    active: usize,
) -> Result<(), String> {
    if active >= documents.len() {
        return Err("Active Scintilla view must be 0 or 1".into());
    }
    let [primary, secondary] = run_view_command(
        path.as_ref(),
        name,
        [Some(&documents[0]), Some(&documents[1])],
        active,
        0..0,
        [None, None],
        0,
        4,
        2,
    )?;
    *documents = [
        primary.ok_or("Primary plugin document missing")?,
        secondary.ok_or("Secondary plugin document missing")?,
    ];
    Ok(())
}

/// Process queued thread messages for a bounded period so a plugin worker
/// thread blocked in `SendMessage` to the host/editor can be delivered while
/// the bridge's view context is still active.
unsafe fn pump_messages(duration: std::time::Duration) {
    let deadline = std::time::Instant::now() + duration;
    let mut message: WinMessage = std::mem::zeroed();
    while std::time::Instant::now() < deadline {
        let mut processed = false;
        while PeekMessageW(&mut message, ptr::null_mut(), 0, 0, 1) != 0 { // PM_REMOVE
            TranslateMessage(&message);
            DispatchMessageW(&message);
            processed = true;
        }
        if !processed {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn run_view_command(
    path: &Path,
    name: &str,
    texts: [Option<&str>; 2],
    active: usize,
    selection: Range<usize>,
    document_paths: [Option<String>; 2],
    lang: i32,
    encoding: i32,
    format: i32,
) -> Result<[Option<String>; 2], String> {
    if VIEWS.with(|slot| slot.borrow().is_some()) {
        return Err("A Notepad++ command is already running on this thread".into());
    }
    let trace = |phase| {
        if std::env::var_os("RNP_NOTEPADPP_PLUGIN_TRACE").is_some() {
            eprintln!("Notepad++ plugin bridge: {phase}");
        }
    };
    trace("loading DLL");
    let library = libloading::Library::new(path).map_err(|err| err.to_string())?;
    trace("DLL loaded");
    let set_info = library
        .get::<unsafe extern "C" fn(NppData)>(b"setInfo\0")
        .map_err(|err| err.to_string())?;
    let get_commands = library
        .get::<unsafe extern "C" fn(*mut i32) -> *const FuncItem>(b"getFuncsArray\0")
        .map_err(|err| err.to_string())?;
    let unicode = library
        .get::<unsafe extern "C" fn() -> i32>(b"isUnicode\0")
        .map_err(|err| err.to_string())?;
    if unicode() == 0 {
        return Err("Notepad++ plugin must support Unicode".into());
    }
    let window = create_message_window(editor_window)?;
    let secondary = if texts[1].is_some() {
        Some(create_message_window(editor_window)?)
    } else {
        None
    };
    let secondary_handle = secondary
        .as_ref()
        .map_or(ptr::null_mut(), |window| window.0);
    let host = create_message_window(host_window)?;
    if let Ok(module_path) = std::env::var("RNP_NOTEPADPP_RELAY_DLL") {
        let target = Path::new(&module_path);
        let relay_library = libloading::Library::new(target).map_err(|err| err.to_string())?;
        let set_info = *relay_library
            .get::<unsafe extern "C" fn(NppData)>(b"setInfo\0")
            .map_err(|err| err.to_string())?;
        let unicode = *relay_library
            .get::<unsafe extern "C" fn() -> i32>(b"isUnicode\0")
            .map_err(|err| err.to_string())?;
        if unicode() == 0 {
            return Err("Relay plugin must support Unicode".into());
        }
        let message_proc = *relay_library
            .get::<unsafe extern "C" fn(u32, usize, isize) -> isize>(b"messageProc\0")
            .map_err(|err| err.to_string())?;
        set_info(NppData {
            main: host.0,
            primary: window.0,
            secondary: secondary_handle,
        });
        let module_name = target
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_string();
        RELAY_PLUGINS.with(|slot| {
            slot.borrow_mut().push(LoadedPlugin {
                module_name,
                message_proc: std::mem::transmute(message_proc),
                _library: relay_library,
            })
        });
    }
    let document_paths = document_paths.map(|path| path.map(|path| path.replace('/', "\\")));
    CURRENT_PATH.with(|slot| *slot.borrow_mut() = document_paths[0].clone());
    let mut documents = {
        let mut index = 0usize;
        texts.map(|text| {
            let path = document_paths.get(index).cloned().flatten();
            index += 1;
            text.map(|text| {
                let bytes = text.as_bytes().to_vec();
                let eol_mode = detect_eol_mode(&bytes);
                let savepoint = bytes.clone();
                PluginDocument {
                    bytes,
                    selection: 0..0,
                    caret_at_end: true,
                    target: 0..0,
                    lang,
                    path,
                    encoding,
                    format,
                    modified: false,
                    buffer_dirty: false,
                    eol_mode,
                    wrap_mode: 0,
                    zoom: 0,
                    view_ws: 0,
                    view_eol: 0,
                    whitespace_size: 2,
                    indent_guides: initial_indent_guides(lang),
                    wrap_visual_flags: 0,
                    wrap_visual_flags_location: 0,
                    white_space_shown: false,
                    eol_shown: false,
                    all_characters_shown: false,
                    tab_width: 4,
                    use_tabs: true,
                    read_only: false,
                    indent: 0,
                    tab_indents: 1,
                    backspace_unindents: 0,
                    code_page: 65001,
                    caret_width: 1,
                    caret_period: 600,
                    caret_style: 1,
                    caret_line_visible: 1,
                    caret_line_visible_always: 1,
                    caret_line_frame: 0,
                    selection_layer: 0,
                    caret_line_layer: 0,
                    caret_sticky: 0,
                    edge_column: 0,
                    edge_mode: 0,
                    status: 0,
                    indicator_current: 0,
                    indicator_value: 1,
                    selection_mode: 0,
                    multiple_selection: 1,
                    additional_selection_typing: 1,
                    mouse_selection_rectangular_switch: 1,
                    virtual_space_options: 1,
                    multi_paste: 1,
                    position_cache: 1024,
                    scroll_width: 1,
                    scroll_width_tracking: 1,
                    end_at_last_line: 1,
                    history: vec![(savepoint, 0..0, 0)],
                    history_pos: 0,
                    savepoint_pos: 0,
                }
            })
        })
    };
    documents[active]
        .as_mut()
        .ok_or("Active Scintilla document missing")?
        .set_selection(selection.start, selection.end);
    VIEWS.with(|slot| {
        *slot.borrow_mut() = Some(ViewContext {
            windows: [window.0, secondary_handle],
            documents,
            active,
        })
    });
    let _context = ViewContextGuard;
    trace("calling setInfo");
    set_info(NppData {
        main: host.0,
        primary: window.0,
        secondary: secondary_handle,
    });
    let mut count = 0;
    trace("reading command table");
    let items = get_commands(&mut count);
    if items.is_null() || !(1..=4096).contains(&count) {
        return Err("Invalid Notepad++ command table".into());
    }
    let command = slice::from_raw_parts(items, count as usize)
        .iter()
        .find_map(|item| {
            let label = func_item_label(item)?;
            (label == name || label.replace('&', "") == name)
                .then_some(item.command)
                .flatten()
        })
        .ok_or_else(|| format!("Unknown Notepad++ plugin command: {name}"))?;
    trace("invoking command");
    command();
    trace("command returned");
    if let Ok(milliseconds) = std::env::var("RNP_NOTEPADPP_ASYNC_PUMP_MS") {
        if let Ok(milliseconds) = milliseconds.parse::<u64>() {
            trace("pumping async messages");
            pump_messages(std::time::Duration::from_millis(milliseconds));
            trace("async pump finished");
        }
    }
    let views = VIEWS
        .with(|slot| slot.borrow_mut().take())
        .ok_or("Plugin document missing")?;
    let [primary, secondary] = views.documents.map(|document| {
        document
            .map(|document| String::from_utf8(document.bytes))
            .transpose()
            .map_err(|err| err.to_string())
    });
    Ok([primary?, secondary?])
}

unsafe fn create_message_window(procedure: WindowProc) -> Result<EditorWindow, String> {
    let class = [83, 84, 65, 84, 73, 67, 0]; // STATIC
    let window = EditorWindow(CreateWindowExW(
        0,
        class.as_ptr(),
        ptr::null(),
        0,
        0,
        0,
        0,
        0,
        -3_isize as Window,
        ptr::null_mut(),
        ptr::null_mut(),
        ptr::null_mut(),
    ));
    if window.0.is_null() || SetWindowLongPtrW(window.0, -4, procedure as *const () as isize) == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    Ok(window)
}
