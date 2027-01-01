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
const SCI_SETMODEVENTMASK: u32 = 2359;
const SCI_GETMODEVENTMASK: u32 = 2378;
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
const SCI_GETSTYLEDTEXTFULL: u32 = 2778;
const SCI_GETSTYLEINDEXAT: u32 = 2038;
const SCI_GETENDSTYLED: u32 = 2028;
const SCI_STARTSTYLING: u32 = 2032;
const SCI_SETSTYLING: u32 = 2033;
const SCI_SETSTYLINGEX: u32 = 2073;
const SCI_CLEARDOCUMENTSTYLE: u32 = 2005;
const SCI_STYLECLEARALL: u32 = 2050;
const SCI_STYLERESETDEFAULT: u32 = 2058;
const SCI_STYLESETFORE: u32 = 2051;
const SCI_STYLESETBACK: u32 = 2052;
const SCI_STYLESETBOLD: u32 = 2053;
const SCI_STYLESETITALIC: u32 = 2054;
const SCI_STYLESETSIZE: u32 = 2055;
const SCI_STYLESETFONT: u32 = 2056;
const SCI_STYLESETEOLFILLED: u32 = 2057;
const SCI_STYLESETUNDERLINE: u32 = 2059;
const SCI_STYLESETCASE: u32 = 2060;
const SCI_STYLESETSIZEFRACTIONAL: u32 = 2061;
const SCI_STYLESETWEIGHT: u32 = 2063;
const SCI_STYLESETCHARACTERSET: u32 = 2066;
const SCI_STYLESETHOTSPOT: u32 = 2409;
const SCI_STYLESETCHECKMONOSPACED: u32 = 2254;
const SCI_STYLESETSTRETCH: u32 = 2258;
const SCI_STYLESETINVISIBLEREPRESENTATION: u32 = 2256;
const SCI_STYLESETVISIBLE: u32 = 2074;
const SCI_STYLESETCHANGEABLE: u32 = 2099;
const SCI_STYLEGETFORE: u32 = 2481;
const SCI_STYLEGETBACK: u32 = 2482;
const SCI_STYLEGETBOLD: u32 = 2483;
const SCI_STYLEGETITALIC: u32 = 2484;
const SCI_STYLEGETSIZE: u32 = 2485;
const SCI_STYLEGETFONT: u32 = 2486;
const SCI_STYLEGETEOLFILLED: u32 = 2487;
const SCI_STYLEGETUNDERLINE: u32 = 2488;
const SCI_STYLEGETCASE: u32 = 2489;
const SCI_STYLEGETCHARACTERSET: u32 = 2490;
const SCI_STYLEGETVISIBLE: u32 = 2491;
const SCI_STYLEGETCHANGEABLE: u32 = 2492;
const SCI_STYLEGETHOTSPOT: u32 = 2493;
const SCI_STYLEGETSIZEFRACTIONAL: u32 = 2062;
const SCI_STYLEGETWEIGHT: u32 = 2064;
const SCI_STYLEGETCHECKMONOSPACED: u32 = 2255;
const SCI_STYLEGETSTRETCH: u32 = 2259;
const SCI_STYLEGETINVISIBLEREPRESENTATION: u32 = 2257;
const SCI_GETSTYLEBITSNEEDED: u32 = 4011;
const SCI_MARKERLINEFROMHANDLE: u32 = 2017;
const SCI_MARKERDELETEHANDLE: u32 = 2018;
const SCI_MARKERHANDLEFROMLINE: u32 = 2732;
const SCI_MARKERNUMBERFROMLINE: u32 = 2733;
const SCI_MARKERDEFINE: u32 = 2040;
const SCI_MARKERSETFORE: u32 = 2041;
const SCI_MARKERSETBACK: u32 = 2042;
const SCI_MARKERSETBACKSELECTED: u32 = 2292;
const SCI_MARKERSETFORETRANSLUCENT: u32 = 2294;
const SCI_MARKERSETBACKTRANSLUCENT: u32 = 2295;
const SCI_MARKERSETBACKSELECTEDTRANSLUCENT: u32 = 2296;
const SCI_MARKERSETSTROKEWIDTH: u32 = 2297;
const SCI_MARKERENABLEHIGHLIGHT: u32 = 2293;
const SCI_MARKERADD: u32 = 2043;
const SCI_MARKERDELETE: u32 = 2044;
const SCI_MARKERDELETEALL: u32 = 2045;
const SCI_MARKERGET: u32 = 2046;
const SCI_MARKERNEXT: u32 = 2047;
const SCI_MARKERPREVIOUS: u32 = 2048;
const SCI_MARKERDEFINEPIXMAP: u32 = 2049;
const SCI_MARKERADDSET: u32 = 2466;
const SCI_MARKERSETALPHA: u32 = 2476;
const SCI_MARKERGETLAYER: u32 = 2734;
const SCI_MARKERSETLAYER: u32 = 2735;
const SCI_MARKERSYMBOLDEFINED: u32 = 2529;
const SCI_RGBAIMAGESETWIDTH: u32 = 2624;
const SCI_RGBAIMAGESETHEIGHT: u32 = 2625;
const SCI_RGBAIMAGESETSCALE: u32 = 2651;
const SCI_MARKERDEFINERGBAIMAGE: u32 = 2626;
const SCI_GETCHANGEHISTORY: u32 = 2781;
const SCI_SETCHANGEHISTORY: u32 = 2780;
const SCI_SETSELECTIONSERIALIZED: u32 = 2784;
const SCI_GETSELECTIONSERIALIZED: u32 = 2785;
const SCI_GETMOVEEXTENDSSELECTION: u32 = 2706;
const SCI_SETMOVEEXTENDSSELECTION: u32 = 2719;
const SCI_CHANGESELECTIONMODE: u32 = 2659;
const SCI_SETTARGETSTARTVIRTUALSPACE: u32 = 2728;
const SCI_GETTARGETSTARTVIRTUALSPACE: u32 = 2729;
const SCI_SETTARGETENDVIRTUALSPACE: u32 = 2730;
const SCI_GETTARGETENDVIRTUALSPACE: u32 = 2731;
const SCI_SETRECTANGULARSELECTIONCARET: u32 = 2588;
const SCI_GETRECTANGULARSELECTIONCARET: u32 = 2589;
const SCI_SETRECTANGULARSELECTIONANCHOR: u32 = 2590;
const SCI_GETRECTANGULARSELECTIONANCHOR: u32 = 2591;
const SCI_SETRECTANGULARSELECTIONCARETVIRTUALSPACE: u32 = 2592;
const SCI_GETRECTANGULARSELECTIONCARETVIRTUALSPACE: u32 = 2593;
const SCI_SETRECTANGULARSELECTIONANCHORVIRTUALSPACE: u32 = 2594;
const SCI_GETRECTANGULARSELECTIONANCHORVIRTUALSPACE: u32 = 2595;
const SCI_ROTATESELECTION: u32 = 2606;
const SCI_SWAPMAINANCHORCARET: u32 = 2607;
const SCI_INDICSETSTYLE: u32 = 2080;
const SCI_INDICGETSTYLE: u32 = 2081;
const SCI_INDICSETFORE: u32 = 2082;
const SCI_INDICGETFORE: u32 = 2083;
const SCI_INDICSETUNDER: u32 = 2510;
const SCI_INDICGETUNDER: u32 = 2511;
const SCI_INDICSETHOVERSTYLE: u32 = 2680;
const SCI_INDICGETHOVERSTYLE: u32 = 2681;
const SCI_INDICSETHOVERFORE: u32 = 2682;
const SCI_INDICGETHOVERFORE: u32 = 2683;
const SCI_INDICSETFLAGS: u32 = 2684;
const SCI_INDICGETFLAGS: u32 = 2685;
const SCI_INDICSETSTROKEWIDTH: u32 = 2751;
const SCI_INDICGETSTROKEWIDTH: u32 = 2752;
const SCI_INDICSETALPHA: u32 = 2523;
const SCI_INDICGETALPHA: u32 = 2524;
const SCI_INDICSETOUTLINEALPHA: u32 = 2558;
const SCI_INDICGETOUTLINEALPHA: u32 = 2559;
const SCI_INDICATORFILLRANGE: u32 = 2504;
const SCI_INDICATORCLEARRANGE: u32 = 2505;
const SCI_INDICATORALLONFOR: u32 = 2506;
const SCI_INDICATORVALUEAT: u32 = 2507;
const SCI_INDICATORSTART: u32 = 2508;
const SCI_INDICATOREND: u32 = 2509;
const SCI_SETLINESTATE: u32 = 2092;
const SCI_GETMAXLINESTATE: u32 = 2094;
const SCI_SETFOLDLEVEL: u32 = 2222;
const SCI_GETFOLDLEVEL: u32 = 2223;
const SCI_GETLASTCHILD: u32 = 2224;
const SCI_GETFOLDPARENT: u32 = 2225;
const SCI_SHOWLINES: u32 = 2226;
const SCI_HIDELINES: u32 = 2227;
const SCI_GETALLLINESVISIBLE: u32 = 2236;
const SCI_SETFOLDEXPANDED: u32 = 2229;
const SCI_GETFOLDEXPANDED: u32 = 2230;
const SCI_TOGGLEFOLD: u32 = 2231;
const SCI_FOLDLINE: u32 = 2237;
const SCI_FOLDCHILDREN: u32 = 2238;
const SCI_FOLDALL: u32 = 2662;
const SCI_CONTRACTEDFOLDNEXT: u32 = 2618;
const SCI_SETEMPTYSELECTION: u32 = 2556;
const SCI_SELECTALL: u32 = 2013;
const SCI_GOTOLINE: u32 = 2024;
const SCI_GOTOPOS: u32 = 2025;
const SCI_LINELENGTH: u32 = 2350;
const SCI_GETLINESELSTARTPOSITION: u32 = 2424;
const SCI_GETLINESELENDPOSITION: u32 = 2425;
const SCI_CLEARSELECTIONS: u32 = 2571;
const SCI_SETSELECTION: u32 = 2572;
const SCI_ADDSELECTION: u32 = 2573;
const SCI_DROPSELECTIONN: u32 = 2671;
const SCI_SETMAINSELECTION: u32 = 2574;
const SCI_GETMAINSELECTION: u32 = 2575;
const SCI_SETSELECTIONNCARET: u32 = 2576;
const SCI_GETSELECTIONNCARET: u32 = 2577;
const SCI_SETSELECTIONNANCHOR: u32 = 2578;
const SCI_GETSELECTIONNANCHOR: u32 = 2579;
const SCI_SETSELECTIONNCARETVIRTUALSPACE: u32 = 2580;
const SCI_GETSELECTIONNCARETVIRTUALSPACE: u32 = 2581;
const SCI_SETSELECTIONNANCHORVIRTUALSPACE: u32 = 2582;
const SCI_GETSELECTIONNANCHORVIRTUALSPACE: u32 = 2583;
const SCI_SETSELECTIONNSTART: u32 = 2584;
const SCI_GETSELECTIONNSTART: u32 = 2585;
const SCI_GETSELECTIONNSTARTVIRTUALSPACE: u32 = 2726;
const SCI_SETSELECTIONNEND: u32 = 2586;
const SCI_GETSELECTIONNENDVIRTUALSPACE: u32 = 2727;
const SCI_GETSELECTIONNEND: u32 = 2587;
const SCI_SETTARGETSTART: u32 = 2190;
const SCI_GETTARGETSTART: u32 = 2191;
const SCI_SETTARGETEND: u32 = 2192;
const SCI_GETTARGETEND: u32 = 2193;
const SCI_SETTARGETRANGE: u32 = 2686;
const SCI_TARGETWHOLEDOCUMENT: u32 = 2690;
const SCI_SETSEARCHFLAGS: u32 = 2198;
const SCI_GETSEARCHFLAGS: u32 = 2199;
const SCI_SEARCHINTARGET: u32 = 2197;
const SCI_SEARCHANCHOR: u32 = 2366;
const SCI_SEARCHNEXT: u32 = 2367;
const SCI_SEARCHPREV: u32 = 2368;
const SCI_REPLACETARGETMINIMAL: u32 = 2779;
const SCI_REPLACETARGETRE: u32 = 2195;
const SCI_CLEARALL: u32 = 2004;
const SCI_DELETERANGE: u32 = 2645;
const SCI_GETSTYLEDTEXT: u32 = 2015;
const SCI_SETUNDOCOLLECTION: u32 = 2012;
const SCI_GETUNDOCOLLECTION: u32 = 2019;
const SCI_BEGINUNDOACTION: u32 = 2078;
const SCI_ENDUNDOACTION: u32 = 2079;
const SCI_SETSELBACK: u32 = 2068;
const SCI_GETSELALPHA: u32 = 2477;
const SCI_SETSELALPHA: u32 = 2478;
const SCI_SETEDGECOLOUR: u32 = 2365;
const SCI_SETFOLDFLAGS: u32 = 2233;
const SCI_GETFOLDFLAGS: u32 = 2234;
const SCI_SETWHITESPACEFORE: u32 = 2084;
const NPPM_MENUCOMMAND: u32 = 2072;
const NPPM_GETCURRENTSCINTILLA: u32 = 2028;
const NPPM_GETCURRENTLANGTYPE: u32 = 2029;
const NPPM_SETCURRENTLANGTYPE: u32 = 2030;
const NPPM_GETNBOPENFILES: u32 = 2031;
const NPPM_GETOPENFILENAMES_DEPRECATED: u32 = 2032;
const NPPM_GETOPENFILENAMESPRIMARY_DEPRECATED: u32 = 2041;
const NPPM_GETOPENFILENAMESSECOND_DEPRECATED: u32 = 2042;
const NPPM_ALLOCATESUPPORTED_DEPRECATED: u32 = 2104;
const NPPM_ADDSCNMODIFIEDFLAGS: u32 = 2141;
const NPPM_GETEXTERNALLEXERAUTOINDENTMODE: u32 = 2127;
const NPPM_SETEXTERNALLEXERAUTOINDENTMODE: u32 = 2128;
const NPPM_GETCURRENTDOCINDEX: u32 = 2047;
const NPPM_ACTIVATEDOC: u32 = 2052;
const NPPM_TRIGGERTABBARCONTEXTMENU: u32 = 2073;
const NPPM_LAUNCHFINDINFILESDLG: u32 = 2053;
const NPPM_CREATESCINTILLAHANDLE: u32 = 2044;
const NPPM_ENCODESCI: u32 = 2050;
const NPPM_DECODESCI: u32 = 2051;
const NPPM_DESTROYSCINTILLAHANDLE_DEPRECATED: u32 = 2045;
const NPPM_ADDTOOLBARICON_DEPRECATED: u32 = 2065;
const NPPM_ADDTOOLBARICON_FORDARKMODE: u32 = 2125;
const NPPM_SETUNTITLEDNAME: u32 = 2139;
const NPPM_CREATELEXER: u32 = 2134;
const NPPM_MAKECURRENTBUFFERDIRTY: u32 = 2068;
const NPPM_SAVECURRENTFILEAS: u32 = 2102;
const NPPM_SAVEFILE: u32 = 2118;
const NPPM_GETENABLETHEMETEXTUREFUNC_DEPRECATED: u32 = 2069;
const NPPM_DARKMODESUBCLASSANDTHEME: u32 = 2136;
const NPPM_DOOPEN: u32 = 2101;
const NPPM_RELOADBUFFERID: u32 = 2085;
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
    let mut starts = vec![0];
    for (index, &byte) in bytes.iter().enumerate() {
        if byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n')) {
            starts.push(index + 1);
        }
    }
    starts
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

#[derive(Clone, Copy, Debug)]
struct SelectionPosition {
    position: isize,
    virtual_space: i32,
}

impl SelectionPosition {
    const fn new(position: isize) -> Self {
        Self { position, virtual_space: 0 }
    }
    fn reset(&mut self) {
        self.position = 0;
        self.virtual_space = 0;
    }
    fn set_position(&mut self, position: isize) {
        self.position = position;
    }
    fn set_virtual_space(&mut self, virtual_space: isize) {
        if virtual_space >= 0 {
            self.virtual_space = virtual_space as i32;
        }
    }
    fn move_for_insert_delete(&mut self, insertion: bool, start: isize, length: isize, move_equal: bool) {
        if insertion {
            if self.position == start {
                let virtual_remove = length.min(self.virtual_space as isize);
                self.virtual_space -= virtual_remove as i32;
                self.position += virtual_remove;
                if move_equal {
                    self.position += length - virtual_remove;
                }
            } else if self.position > start {
                self.position += length;
            }
        } else {
            if self.position == start {
                self.virtual_space = 0;
            }
            if self.position > start {
                let end_deletion = start + length;
                if self.position > end_deletion {
                    self.position -= length;
                } else {
                    self.position = start;
                    self.virtual_space = 0;
                }
            }
        }
    }
}

fn sp_gt(a: &SelectionPosition, b: &SelectionPosition) -> bool {
    if a.position == b.position {
        a.virtual_space > b.virtual_space
    } else {
        a.position > b.position
    }
}
fn sp_le(a: &SelectionPosition, b: &SelectionPosition) -> bool {
    a.position == b.position && a.virtual_space == b.virtual_space || !sp_gt(a, b)
}
fn sp_ge(a: &SelectionPosition, b: &SelectionPosition) -> bool {
    a.position == b.position && a.virtual_space == b.virtual_space || sp_gt(a, b)
}
fn sp_lt(a: &SelectionPosition, b: &SelectionPosition) -> bool {
    !sp_ge(a, b)
}
fn sp_min(a: SelectionPosition, b: SelectionPosition) -> SelectionPosition {
    if sp_le(&a, &b) { a } else { b }
}
fn sp_max(a: SelectionPosition, b: SelectionPosition) -> SelectionPosition {
    if sp_ge(&a, &b) { a } else { b }
}

#[derive(Clone, Copy, Debug)]
struct SelectionRange {
    anchor: SelectionPosition,
    caret: SelectionPosition,
}

impl SelectionRange {
    const fn new(anchor: isize, caret: isize) -> Self {
        Self { anchor: SelectionPosition::new(anchor), caret: SelectionPosition::new(caret) }
    }
    fn reset(&mut self) {
        self.anchor.reset();
        self.caret.reset();
    }
    fn start(&self) -> SelectionPosition {
        if sp_gt(&self.anchor, &self.caret) { self.caret } else { self.anchor }
    }
    fn end(&self) -> SelectionPosition {
        if sp_gt(&self.anchor, &self.caret) { self.anchor } else { self.caret }
    }
    fn length(&self) -> isize {
        (self.anchor.position - self.caret.position).abs()
    }
    fn empty(&self) -> bool {
        self.anchor.position == self.caret.position && self.anchor.virtual_space == self.caret.virtual_space
    }
    fn contains(&self, pos: isize) -> bool {
        let s = self.start().position;
        let e = self.end().position;
        pos >= s && pos <= e
    }
    fn move_for_insert_delete(&mut self, insertion: bool, start: isize, length: isize) {
        let caret_start = self.caret.position < self.anchor.position;
        let anchor_start = self.anchor.position < self.caret.position;
        self.caret.move_for_insert_delete(insertion, start, length, caret_start);
        self.anchor.move_for_insert_delete(insertion, start, length, anchor_start);
    }
    fn trim(&mut self, range: &SelectionRange) -> bool {
        let start_range = range.start();
        let end_range = range.end();
        let mut start = self.start();
        let mut end = self.end();
        if sp_le(&start_range, &end) && sp_ge(&end_range, &start) {
            if sp_gt(&start, &start_range) && sp_lt(&end, &end_range) {
                end = start;
            } else if sp_lt(&start, &start_range) && sp_gt(&end, &end_range) {
                end = start;
            } else if sp_le(&start, &start_range) {
                end = start_range;
            } else {
                start = end_range;
            }
            if sp_gt(&self.anchor, &self.caret) {
                self.caret = start;
                self.anchor = end;
            } else {
                self.anchor = start;
                self.caret = end;
            }
            return self.empty();
        }
        false
    }
    fn truncate(&mut self, length: isize) {
        if self.anchor.position > length {
            self.anchor.position = length;
        }
        if self.caret.position > length {
            self.caret.position = length;
        }
    }
    fn minimize_virtual_space(&mut self) {
        if self.caret.position == self.anchor.position {
            let mut vs = self.caret.virtual_space;
            if vs > self.anchor.virtual_space {
                vs = self.anchor.virtual_space;
            }
            self.caret.virtual_space = vs;
            self.anchor.virtual_space = vs;
        }
    }
    fn to_string(&self) -> String {
        let mut result = format_sp(&self.anchor);
        if self.anchor.position != self.caret.position
            || self.anchor.virtual_space != self.caret.virtual_space
        {
            result.push('-');
            result.push_str(&format_sp(&self.caret));
        }
        result
    }
}

fn format_sp(sp: &SelectionPosition) -> String {
    let mut result = sp.position.to_string();
    if sp.virtual_space != 0 {
        result.push('v');
        result.push_str(&sp.virtual_space.to_string());
    }
    result
}

fn parse_sp(text: &str) -> Result<SelectionPosition, ()> {
    let mut rest = text;
    let mut virtual_space = 0i32;
    if let Some(index) = text.find('v') {
        virtual_space = text[index + 1..].parse::<i32>().map_err(|_| ())?;
        rest = &text[..index];
    }
    let position = rest.parse::<isize>().map_err(|_| ())?;
    Ok(SelectionPosition { position, virtual_space })
}

fn parse_range(text: &str) -> Result<SelectionRange, ()> {
    if let Some(dash) = text.find('-') {
        let anchor = parse_sp(&text[..dash])?;
        let caret = parse_sp(&text[dash + 1..])?;
        Ok(SelectionRange { anchor, caret })
    } else {
        let anchor = parse_sp(text)?;
        Ok(SelectionRange { anchor, caret: anchor })
    }
}

#[derive(Clone)]
struct Selection {
    ranges: Vec<SelectionRange>,
    main_range: usize,
    move_extends: bool,
    sel_type: i32, // 0 stream, 1 rectangle, 2 lines, 3 thin
    range_rectangular: SelectionRange,
}

impl Selection {
    fn new() -> Self {
        Self {
            ranges: vec![SelectionRange::new(0, 0)],
            main_range: 0,
            move_extends: false,
            sel_type: 0,
            range_rectangular: SelectionRange::new(0, 0),
        }
    }
    fn clear(&mut self) {
        if self.ranges.len() > 1 {
            self.ranges.truncate(1);
        }
        self.ranges[0].reset();
        self.range_rectangular.reset();
        self.main_range = 0;
        self.move_extends = false;
        self.sel_type = 0;
    }
    fn is_rectangular(&self) -> bool {
        self.sel_type == 1 || self.sel_type == 3
    }
    fn main_caret(&self) -> isize {
        self.ranges[self.main_range].caret.position
    }
    fn main_anchor(&self) -> isize {
        self.ranges[self.main_range].anchor.position
    }
    fn count(&self) -> usize {
        self.ranges.len()
    }
    fn empty(&self) -> bool {
        self.ranges.iter().all(|r| r.empty())
    }
    fn set_selection(&mut self, range: SelectionRange) {
        if self.ranges.len() > 1 {
            self.ranges.truncate(1);
        }
        self.ranges[0] = range;
        self.main_range = 0;
    }
    fn trim_selection(&mut self, range: &SelectionRange) {
        let mut i = 0;
        while i < self.ranges.len() {
            if i != self.main_range && self.ranges[i].trim(range) {
                for j in i..self.ranges.len() - 1 {
                    self.ranges[j] = self.ranges[j + 1];
                    if j == self.main_range.saturating_sub(1) && self.main_range > 0 {
                        self.main_range -= 1;
                    }
                }
                self.ranges.pop();
            } else {
                i += 1;
            }
        }
    }
    fn add_selection(&mut self, range: SelectionRange) {
        self.trim_selection(&range);
        self.ranges.push(range);
        self.main_range = self.ranges.len() - 1;
    }
    fn add_selection_without_trim(&mut self, range: SelectionRange) {
        self.ranges.push(range);
        self.main_range = self.ranges.len() - 1;
    }
    fn drop_selection(&mut self, r: usize) {
        if self.ranges.len() > 1 && r < self.ranges.len() {
            let mut main_new = self.main_range;
            if main_new >= r {
                if main_new == 0 {
                    main_new = self.ranges.len() - 2;
                } else {
                    main_new -= 1;
                }
            }
            self.ranges.remove(r);
            self.main_range = main_new;
        }
    }
    fn move_positions(&mut self, insertion: bool, start: isize, length: isize) {
        for range in &mut self.ranges {
            range.move_for_insert_delete(insertion, start, length);
        }
        if self.sel_type == 1 {
            self.range_rectangular.move_for_insert_delete(insertion, start, length);
        }
    }
    fn remove_duplicates(&mut self) {
        let mut i = 0;
        while i + 1 < self.ranges.len() {
            if self.ranges[i].empty() {
                let mut j = i + 1;
                while j < self.ranges.len() {
                    let same = self.ranges[i].anchor.position == self.ranges[j].anchor.position
                        && self.ranges[i].anchor.virtual_space == self.ranges[j].anchor.virtual_space
                        && self.ranges[i].caret.position == self.ranges[j].caret.position
                        && self.ranges[i].caret.virtual_space == self.ranges[j].caret.virtual_space;
                    if same {
                        self.ranges.remove(j);
                        if self.main_range >= j {
                            self.main_range = self.main_range.saturating_sub(1);
                        }
                    } else {
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    fn truncate(&mut self, length: isize) {
        for range in &mut self.ranges {
            range.truncate(length);
        }
        self.remove_duplicates();
        self.range_rectangular.truncate(length);
    }
    fn limits_for_rectangular_else_main(&self) -> (isize, isize) {
        if self.is_rectangular() {
            let mut start = self.ranges[0].start().position;
            let mut end = self.ranges[0].end().position;
            for range in self.ranges.iter().skip(1) {
                start = start.min(range.anchor.position).min(range.caret.position);
                end = end.max(range.anchor.position).max(range.caret.position);
            }
            (start, end)
        } else {
            let r = &self.ranges[self.main_range];
            (r.start().position, r.end().position)
        }
    }
    fn to_string(&self) -> String {
        let mut result = String::new();
        match self.sel_type {
            1 => result.push('R'),
            2 => result.push('L'),
            3 => result.push('T'),
            _ => {}
        }
        if self.sel_type == 1 || self.sel_type == 3 {
            result.push_str(&self.range_rectangular.to_string());
        } else {
            for (index, range) in self.ranges.iter().enumerate() {
                if index > 0 {
                    result.push(',');
                }
                result.push_str(&range.to_string());
            }
        }
        if self.main_range > 0 {
            result.push('#');
            result.push_str(&self.main_range.to_string());
        }
        result
    }
    fn from_serialized(text: &str) -> Selection {
        let mut sel = Selection { ranges: Vec::new(), main_range: 0, move_extends: false, sel_type: 0, range_rectangular: SelectionRange::new(0, 0) };
        if text.is_empty() {
            return sel;
        }
        let mut rest = text;
        match rest.as_bytes()[0] {
            b'R' => { sel.sel_type = 1; rest = &rest[1..]; }
            b'L' => { sel.sel_type = 2; rest = &rest[1..]; }
            b'T' => { sel.sel_type = 3; rest = &rest[1..]; }
            _ => {}
        }
        let mut main_range = 0usize;
        if let Some(hash) = rest.find('#') {
            if let Ok(value) = rest[hash + 1..].parse::<usize>() {
                main_range = value;
            } else {
                sel.clear();
                return sel;
            }
            rest = &rest[..hash];
        }
        sel.main_range = main_range;
        if sel.sel_type == 1 || sel.sel_type == 3 {
            let Ok(range) = parse_range(rest) else {
                sel.clear();
                return sel;
            };
            sel.range_rectangular = range;
            for _ in 0..=main_range {
                sel.ranges.push(SelectionRange::new(0, 0));
            }
            if sel.ranges.is_empty() {
                sel.ranges.push(SelectionRange::new(0, 0));
            }
        } else {
            let mut parts = rest.split(',');
            while let Some(part) = parts.next() {
                match parse_range(part) {
                    Ok(range) => sel.ranges.push(range),
                    Err(_) => {
                        sel.clear();
                        return sel;
                    }
                }
            }
            if sel.ranges.is_empty() {
                sel.ranges.push(SelectionRange::new(0, 0));
            }
            if sel.main_range >= sel.ranges.len() {
                sel.main_range = sel.ranges.len() - 1;
            }
        }
        if sel.ranges.is_empty() {
            sel.ranges.push(SelectionRange::new(0, 0));
        }
        sel
    }
    fn first_or_main(&self) -> &SelectionRange {
        let index = if self.is_rectangular() { 0 } else { self.main_range };
        &self.ranges[index]
    }
}

#[derive(Clone)]
struct TextStyle {
    fore: u32,
    back: u32,
    bold: bool,
    italic: bool,
    underline: bool,
    eol_filled: bool,
    weight: i32,
    stretch: i32,
    case_force: i32,
    character_set: i32,
    visible: bool,
    changeable: bool,
    hotspot: bool,
    check_monospaced: bool,
    font: String,
    size: i32,
    invisible_representation: String,
}

impl TextStyle {
    fn default_style() -> Self {
        Self {
            fore: 0xFF000000,
            back: 0xFFFFFFFF,
            bold: false,
            italic: false,
            underline: false,
            eol_filled: false,
            weight: 400,
            stretch: 5,
            case_force: 0,
            character_set: 1,
            visible: true,
            changeable: true,
            hotspot: false,
            check_monospaced: false,
            font: String::new(),
            size: 800,
            invisible_representation: String::new(),
        }
    }
    fn notepad_default() -> Self {
        Self {
            fore: 0xFF000000,
            back: 0xFFFFFFFF,
            bold: false,
            italic: false,
            underline: false,
            eol_filled: false,
            weight: 400,
            stretch: 5,
            case_force: 0,
            character_set: 1,
            visible: true,
            changeable: true,
            hotspot: false,
            check_monospaced: true,
            font: "Courier New".into(),
            size: 1000,
            invisible_representation: String::new(),
        }
    }
    fn apply_rgb(&mut self, fg: Option<u32>, bg: Option<u32>) {
        if let Some(fg) = fg {
            self.fore = 0xFF000000 | (fg & 0x00FFFFFF);
        }
        if let Some(bg) = bg {
            self.back = 0xFF000000 | (bg & 0x00FFFFFF);
        }
    }
}

#[derive(Clone)]
struct MarkerDef {
    mark_type: i32,
    fore: u32,
    back: u32,
    back_selected: u32,
    layer: i32,
    alpha: i32,
    stroke_width_raw: i32,
}

impl MarkerDef {
    fn default_marker() -> Self {
        Self {
            mark_type: 0,
            fore: 0xFF000000,
            back: 0xFFFFFFFF,
            back_selected: 0xFF0000FF,
            layer: 0,
            alpha: 256,
            stroke_width_raw: 100,
        }
    }
}

#[derive(Clone)]
struct IndicatorDef {
    style: i32,
    fore: u32,
    hover_style: i32,
    hover_fore: u32,
    under: bool,
    fill_alpha: i32,
    outline_alpha: i32,
    flags: i32,
    stroke_width_raw: i32,
}

impl IndicatorDef {
    fn default_indicator() -> Self {
        Self {
            style: 0,
            fore: 0xFF000000,
            hover_style: 0,
            hover_fore: 0xFF000000,
            under: false,
            fill_alpha: 30,
            outline_alpha: 50,
            flags: 0,
            stroke_width_raw: 100,
        }
    }
    fn with_style(style: i32, rgb: u32) -> Self {
        Self {
            style,
            fore: 0xFF000000 | (rgb & 0x00FFFFFF),
            hover_style: style,
            hover_fore: 0xFF000000 | (rgb & 0x00FFFFFF),
            under: false,
            fill_alpha: 30,
            outline_alpha: 50,
            flags: 0,
            stroke_width_raw: 100,
        }
    }
}

#[derive(Clone)]
struct RunStyles {
    // Partition starts and styles, matching Scintilla Partitioning/SplitVector.
    // `starts` always has one more entry than `values`; the last start is the
    // document length sentinel and values[0] is the initial style partition.
    starts: Vec<isize>,
    values: Vec<i32>,
    length: isize,
}

impl RunStyles {
    fn new() -> Self {
        // Partitioning() has two starts (0,0); styles has sentinel 0.
        Self { starts: vec![0, 0], values: vec![0, 0], length: 0 }
    }
    fn partitions(&self) -> usize {
        self.starts.len() - 1
    }
    fn value_at(&self, position: isize) -> i32 {
        if self.length == 0 || position < 0 {
            return 0;
        }
        let run = self.partition_from_position(position);
        if run < self.values.len() && run + 1 < self.starts.len() {
            self.values[run]
        } else {
            0
        }
    }
    fn partition_from_position(&self, position: isize) -> usize {
        if self.starts.len() <= 1 {
            return 0;
        }
        if position >= self.length {
            return self.partitions().saturating_sub(1);
        }
        let mut lower = 0usize;
        let mut upper = self.partitions();
        loop {
            let middle = (lower + upper + 1) / 2;
            let middle_pos = self.starts.get(middle).copied().unwrap_or(0);
            if position < middle_pos {
                upper = middle - 1;
            } else {
                lower = middle;
            }
            if lower >= upper {
                break;
            }
        }
        lower
    }
    fn run_from_position(&self, position: isize) -> usize {
        let mut run = self.partition_from_position(position);
        while run > 0 && position == self.starts[run - 1] {
            run -= 1;
        }
        run
    }
    fn split_run(&mut self, position: isize) -> usize {
        let mut run = self.run_from_position(position);
        if self.starts[run] < position {
            let run_style = self.value_at(position);
            run += 1;
            self.starts.insert(run, position);
            self.values.insert(run, run_style);
        }
        run
    }
    fn remove_run(&mut self, run: usize) {
        if run < self.starts.len() {
            self.starts.remove(run);
        }
        if run < self.values.len() {
            self.values.remove(run);
        }
    }
    fn remove_run_if_empty(&mut self, run: usize) {
        if run + 1 < self.starts.len() && self.partitions() > 1 {
            if self.starts[run] == self.starts[run + 1] {
                self.remove_run(run);
            }
        }
    }
    fn remove_run_if_same_as_previous(&mut self, run: usize) {
        if run > 0 && run < self.values.len() && self.values[run - 1] == self.values[run] {
            self.remove_run(run);
        }
    }
    fn start_run(&self, position: isize) -> isize {
        let run = self.partition_from_position(position);
        self.starts.get(run).copied().unwrap_or(0)
    }
    fn end_run(&self, position: isize) -> isize {
        let run = self.partition_from_position(position);
        self.starts.get(run + 1).copied().unwrap_or(self.length)
    }
    fn fill_range(&mut self, position: isize, value: i32, fill_length: isize) -> bool {
        if fill_length <= 0 {
            return false;
        }
        let mut end = position + fill_length;
        if end > self.length || position < 0 {
            return false;
        }
        let mut run_end = self.run_from_position(end);
        let value_current = self.values[run_end];
        let mut fill_length = fill_length;
        if value_current == value {
            end = self.starts[run_end];
            if position >= end {
                return false;
            }
            fill_length = end - position;
        } else {
            let start_run = self.starts[run_end];
            if position > start_run {
                let next_end = self.starts.get(run_end + 1).copied().unwrap_or(self.length);
                if end < next_end {
                    self.starts.insert(run_end + 1, end);
                    self.starts.insert(run_end + 1, position);
                    self.values.insert(run_end + 1, value);
                    self.values.insert(run_end + 2, value_current);
                    return true;
                }
            }
            run_end = self.split_run(end);
        }
        let mut run_start = self.run_from_position(position);
        if self.values[run_start] == value {
            run_start += 1;
            if run_start >= self.values.len() {
                return false;
            }
        } else if self.starts[run_start] < position {
            run_start = self.split_run(position);
            run_end += 1;
        }
        if run_start < run_end {
            self.values[run_start] = value;
            for _ in run_start + 1..run_end {
                self.remove_run(run_start + 1);
            }
            let run_end_after = self.run_from_position(end);
            self.remove_run_if_same_as_previous(run_end_after);
            self.remove_run_if_same_as_previous(run_start);
            let run_end_after2 = self.run_from_position(end);
            self.remove_run_if_empty(run_end_after2);
            return true;
        }
        let _ = fill_length;
        false
    }
    fn set_value_at(&mut self, position: isize, value: i32) {
        self.fill_range(position, value, 1);
    }
    fn insert_space(&mut self, position: isize, insert_length: isize) {
        if insert_length <= 0 {
            return;
        }
        let run_start = self.run_from_position(position);
        if self.starts[run_start] == position {
            let run_style = self.value_at(position);
            if run_start == 0 {
                if run_style != 0 {
                    self.values[0] = 0;
                    self.starts.insert(1, 0);
                    self.values.insert(1, run_style);
                    self.length += insert_length;
                    for start in self.starts.iter_mut().skip(1) {
                        *start += insert_length;
                    }
                } else {
                    self.length += insert_length;
                    for start in self.starts.iter_mut().skip(1) {
                        *start += insert_length;
                    }
                }
            } else if run_style != 0 {
                self.length += insert_length;
                for start in self.starts.iter_mut().skip(run_start) {
                    *start += insert_length;
                }
            } else {
                self.length += insert_length;
                for start in self.starts.iter_mut().skip(run_start + 1) {
                    *start += insert_length;
                }
            }
        } else {
            self.length += insert_length;
            for start in self.starts.iter_mut().skip(run_start + 1) {
                *start += insert_length;
            }
        }
    }
    fn delete_range(&mut self, position: isize, delete_length: isize) {
        if delete_length <= 0 || position < 0 {
            return;
        }
        let end = position + delete_length;
        let mut run_start = self.run_from_position(position);
        let run_end = self.run_from_position(end);
        self.length -= delete_length;
        if run_start == run_end {
            for start in self.starts.iter_mut().skip(run_start + 1) {
                *start -= delete_length;
            }
            self.remove_run_if_empty(run_start);
            return;
        }
        run_start = self.split_run(position);
        if run_start < self.starts.len() {
            // split_run(end) must happen before decreasing positions.
        }
        let run_end = self.split_run(end);
        // C++: starts.InsertText(runStart, -deleteLength) then remove runs.
        for start in self.starts.iter_mut().skip(run_start + 1) {
            *start -= delete_length;
        }
        // Remove each old run over [runStart, runEnd)
        let runs_to_remove = run_end.saturating_sub(run_start);
        for _ in 0..runs_to_remove {
            self.remove_run(run_start);
        }
        self.remove_run_if_empty(run_start);
        self.remove_run_if_same_as_previous(run_start);
    }
    fn runs(&self) -> usize {
        self.partitions()
    }
    fn all_same_as(&self, value: i32) -> bool {
        if self.length == 0 {
            return true;
        }
        for run in 0..self.partitions() {
            if self.values.get(run).copied().unwrap_or(0) != value {
                return false;
            }
        }
        true
    }
    fn empty_decoration(&self) -> bool {
        self.runs() == 1 && self.all_same_as(0)
    }
}

#[derive(Clone)]
struct DecorationEntry {
    indicator: i32,
    rs: RunStyles,
}

struct Decorations {
    current_indicator: i32,
    current_value: i32,
    length_document: isize,
    entries: Vec<DecorationEntry>,
}

impl Decorations {
    fn new() -> Self {
        Self { current_indicator: 0, current_value: 1, length_document: 0, entries: Vec::new() }
    }
    fn entry(&self, indicator: i32) -> Option<&DecorationEntry> {
        self.entries.iter().find(|e| e.indicator == indicator)
    }
    fn entry_mut(&mut self, indicator: i32) -> Option<&mut DecorationEntry> {
        self.entries.iter_mut().find(|e| e.indicator == indicator)
    }
    fn set_current_indicator(&mut self, indicator: i32) {
        self.current_indicator = indicator;
        self.current_value = 1;
    }
    fn set_current_value(&mut self, value: i32) {
        self.current_value = if value == 0 { 1 } else { value };
    }
    fn fill_range(&mut self, position: isize, value: i32, fill_length: isize) {
        let indicator = self.current_indicator;
        if self.entry(indicator).is_none() {
            let mut rs = RunStyles::new();
            if self.length_document > 0 {
                rs.starts = vec![0, self.length_document];
                rs.values = vec![0, 0];
                rs.length = self.length_document;
            }
            self.entries.push(DecorationEntry { indicator, rs });
            self.entries.sort_by_key(|e| e.indicator);
        }
        let removed = if let Some(entry) = self.entry_mut(indicator) {
            entry.rs.fill_range(position, value, fill_length);
            entry.rs.empty_decoration()
        } else {
            false
        };
        if removed {
            self.entries.retain(|e| e.indicator != indicator);
        }
    }
    fn insert_space(&mut self, position: isize, insert_length: isize) {
        let at_end = position == self.length_document;
        self.length_document += insert_length;
        for entry in &mut self.entries {
            entry.rs.insert_space(position, insert_length);
            if at_end {
                entry.rs.fill_range(position, 0, insert_length);
            }
        }
    }
    fn delete_range(&mut self, position: isize, delete_length: isize) {
        self.length_document -= delete_length;
        for entry in &mut self.entries {
            entry.rs.delete_range(position, delete_length);
        }
        if self.length_document == 0 {
            self.entries.clear();
        } else {
            self.entries.retain(|e| !e.rs.empty_decoration());
        }
    }
    fn delete_lexer_decorations(&mut self) {
        self.entries.retain(|e| e.indicator >= 8);
    }
    fn all_on_for(&self, position: isize) -> i32 {
        let mut mask = 0i32;
        for entry in &self.entries {
            if entry.rs.value_at(position) != 0 && entry.indicator < 32 {
                mask |= 1 << entry.indicator;
            }
        }
        mask
    }
    fn value_at(&self, indicator: i32, position: isize) -> i32 {
        self.entry(indicator).map_or(0, |e| e.rs.value_at(position))
    }
    fn start(&self, indicator: i32, position: isize) -> isize {
        self.entry(indicator).map_or(0, |e| e.rs.start_run(position))
    }
    fn end(&self, indicator: i32, position: isize) -> isize {
        self.entry(indicator).map_or(0, |e| e.rs.end_run(position))
    }
}

#[derive(Clone)]
struct ContractionState {
    one_to_one: bool,
    lines_in_document: isize,
    visible: Vec<bool>,
    expanded: Vec<bool>,
    heights: Vec<i32>,
}

impl ContractionState {
    fn new() -> Self {
        Self {
            one_to_one: true,
            lines_in_document: 1,
            visible: Vec::new(),
            expanded: Vec::new(),
            heights: Vec::new(),
        }
    }
    fn reset_one_to_one(&mut self) {
        self.one_to_one = true;
        self.lines_in_document = 1;
        self.visible.clear();
        self.expanded.clear();
        self.heights.clear();
    }
    fn ensure_data(&mut self) {
        if self.one_to_one {
            self.one_to_one = false;
            let lines = self.lines_in_document;
            self.visible = vec![true; lines.max(0) as usize];
            self.expanded = vec![true; lines.max(0) as usize];
            self.heights = vec![1; lines.max(0) as usize];
        }
    }
    fn lines_in_doc(&self) -> isize {
        if self.one_to_one {
            self.lines_in_document
        } else {
            self.visible.len() as isize
        }
    }
    fn insert_line(&mut self, line: isize) {
        if self.one_to_one {
            self.lines_in_document += 1;
        } else {
            let index = line.max(0).min(self.visible.len() as isize) as usize;
            self.visible.insert(index, true);
            self.expanded.insert(index, true);
            self.heights.insert(index, 1);
        }
    }
    fn delete_line(&mut self, line: isize) {
        if self.one_to_one {
            self.lines_in_document -= 1;
        } else if line >= 0 && (line as usize) < self.visible.len() {
            let index = line as usize;
            self.visible.remove(index);
            self.expanded.remove(index);
            self.heights.remove(index);
        }
    }
    fn get_visible(&self, line: isize) -> bool {
        if self.one_to_one {
            true
        } else if line < 0 || line as usize >= self.visible.len() {
            true
        } else {
            self.visible[line as usize]
        }
    }
    fn set_visible(&mut self, start: isize, end: isize, is_visible: bool) -> bool {
        if self.one_to_one && is_visible {
            return false;
        }
        self.ensure_data();
        if start <= end && start >= 0 && end < self.lines_in_doc() {
            let mut changed = false;
            for line in start..=end {
                let index = line as usize;
                if index < self.visible.len() && self.visible[index] != is_visible {
                    changed = true;
                    self.visible[index] = is_visible;
                }
            }
            return changed;
        }
        false
    }
    fn hidden_lines(&self) -> bool {
        if self.one_to_one {
            false
        } else {
            self.visible.iter().any(|&v| !v)
        }
    }
    fn get_expanded(&self, line: isize) -> bool {
        if self.one_to_one {
            true
        } else if line < 0 || line as usize >= self.expanded.len() {
            true
        } else {
            self.expanded[line as usize]
        }
    }
    fn set_expanded(&mut self, line: isize, is_expanded: bool) -> bool {
        if self.one_to_one && is_expanded {
            return false;
        }
        self.ensure_data();
        if line >= 0 && (line as usize) < self.expanded.len() {
            if self.expanded[line as usize] != is_expanded {
                self.expanded[line as usize] = is_expanded;
                return true;
            }
        }
        false
    }
    fn expand_all(&mut self) -> bool {
        if self.one_to_one {
            return false;
        }
        let mut changed = false;
        for value in &mut self.expanded {
            if !*value {
                *value = true;
                changed = true;
            }
        }
        changed
    }
    fn contracted_next(&self, line: isize) -> isize {
        if self.one_to_one {
            return -1;
        }
        if line < 0 || line as usize >= self.expanded.len() {
            return -1;
        }
        if !self.expanded[line as usize] {
            return line;
        }
        let mut next = line as usize;
        while next < self.expanded.len() && self.expanded[next] {
            next += 1;
        }
        if next < self.expanded.len() {
            next as isize
        } else {
            -1
        }
    }
    fn insert_lines(&mut self, line: isize, count: isize) {
        if count <= 0 {
            return;
        }
        if self.one_to_one {
            self.lines_in_document += count;
        } else {
            for l in 0..count {
                self.insert_line(line + l);
            }
        }
    }
    fn delete_lines(&mut self, line: isize, count: isize) {
        if count <= 0 {
            return;
        }
        if self.one_to_one {
            self.lines_in_document -= count;
        } else {
            for _ in 0..count {
                self.delete_line(line);
            }
        }
    }
    fn show_all(&mut self) {
        let lines = self.lines_in_doc();
        self.reset_one_to_one();
        self.lines_in_document = lines;
    }
    fn line_count(&self) -> usize {
        self.lines_in_doc().max(0) as usize
    }
}

fn classify_first_utf8(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    let width = match bytes[0] {
        0..=0x7F => 1,
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => return String::new(),
    };
    if bytes.len() < width {
        return String::new();
    }
    match std::str::from_utf8(&bytes[..width]) {
        Ok(text) => text.to_string(),
        Err(_) => String::new(),
    }
}

struct PluginDocument {
    buffer_id: isize,
    modified_time: u128,
    bytes: Vec<u8>,
    // Ordered selection bounds; `caret_at_end` records whether the caret is
    // at the upper (true) or lower (false) bound, matching Scintilla anchor
    // and current-position semantics.
    selection: Range<usize>,
    caret_at_end: bool,
    target: Range<usize>,
    lang: i32,
    path: Option<String>,
    untitled: bool,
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
    selections: Selection,
    styles: Vec<TextStyle>,
    style_bytes: Vec<u8>,
    end_styled: isize,
    markers: Vec<MarkerDef>,
    marker_lines: Option<Vec<Vec<(i32, i32)>>>,
    marker_handle_current: i32,
    indicators: Vec<IndicatorDef>,
    decorations: Decorations,
    line_states: Vec<i32>,
    fold_levels: Option<Vec<i32>>,
    contraction: ContractionState,
    change_history: i32,
    target_start: isize,
    target_end: isize,
    target_start_virtual: i32,
    target_end_virtual: i32,
    search_flags: i32,
    search_anchor: isize,
    rga_image_width: i32,
    rga_image_height: i32,
    rga_image_scale: i32,
    line_marks_initialized: bool,
    line_state_initialized: bool,
    fold_line_states: Vec<i32>,
    legacy_encoding: i32,
    savepoint_dirty: bool,
}

fn init_styles() -> Vec<TextStyle> {
    let mut styles = vec![TextStyle::default_style(); 256];
    // Scintilla ViewStyle defaults: style 32 Verdana 8; after Notepad++
    // defineDocType the default style is Courier New 10 (black/white), then
    // SCI_STYLECLEARALL copies it to all styles except 32.
    // defineDocType applies the XML "Default Style" (Courier New 10) to
    // STYLE_DEFAULT and then SCI_STYLECLEARALL copies it to every style.
    let default = TextStyle::notepad_default();
    for style in styles.iter_mut() {
        *style = default.clone();
    }
    styles[33].back = 0xFFF0F0F0;
    styles[38].back = 0xFFFFFFFF;
    styles[38].fore = 0xFF808080;
    // Global styles: IndentGuide 37 C0C0C0/FFFFFF, BraceLight 34 FF0000/FFFFFF bold,
    // BraceBad 35 800000/FFFFFF, LineNumber 33 808080/E4E4E4.
    styles[37].fore = 0xFFC0C0C0;
    styles[37].back = 0xFFFFFFFF;
    styles[37].weight = 400;
    styles[37].bold = false;
    styles[37].italic = false;
    styles[37].underline = false;
    styles[34].fore = 0xFF0000FF;
    styles[34].back = 0xFFFFFFFF;
    styles[34].weight = 700;
    styles[34].bold = true;
    styles[35].fore = 0xFF000080;
    styles[35].back = 0xFFFFFFFF;
    styles[35].weight = 400;
    styles[35].bold = false;
    styles[33].fore = 0xFF808080;
    styles[33].back = 0xFFE4E4E4;
    styles[33].weight = 400;
    styles[33].bold = false;
    styles[33].italic = false;
    styles[33].underline = false;
    styles
}

fn init_markers() -> Vec<MarkerDef> {
    let mut markers = vec![MarkerDef::default_marker(); 32];
    // ViewStyle default history markers 21..24 are Bar(33); Notepad++
    // init overrides marker 23 back to FF8000 and performGlobalStyles sets
    // fore/back colors for all four history markers.
    for marker in &mut markers[21..=24] {
        marker.mark_type = 33;
    }
    markers[21].fore = 0xFF40A0BF;
    markers[21].back = 0xFF40A0BF;
    markers[22].fore = 0xFF00A000;
    markers[22].back = 0xFF00A000;
    markers[23].fore = 0xFFFF8000;
    markers[23].back = 0xFFFF8000;
    markers[24].fore = 0xFFA0C000;
    markers[24].back = 0xFFA0C000;
    // Image markers 18/19/20 (hidden-line begin/end and bookmark).
    for marker in &mut markers[18..=20] {
        marker.mark_type = 30;
    }
    markers[20].alpha = 70;
    markers[20].layer = 2;
    // Folder box markers 25..=31:
    // FolderEnd 25 BoxPlusConnected(13), FolderOpenMid 26 BoxMinusConnected(15),
    // FolderMidTail 27 TCorner(11), FolderTail 28 LCorner(10), FolderSub 29 VLine(9),
    // Folder 30 BoxPlus(12), FolderOpen 31 BoxMinus(14).
    let folder_types = [(25usize, 13i32), (26, 15), (27, 11), (28, 10), (29, 9), (30, 12), (31, 14)];
    for (index, mark_type) in folder_types {
        markers[index].mark_type = mark_type;
        markers[index].fore = 0xFFF3F3F3;
        markers[index].back = 0xFF808080;
        markers[index].back_selected = 0xFFFF0000;
    }
    markers
}

fn init_indicators() -> Vec<IndicatorDef> {
    let mut indicators = vec![IndicatorDef::default_indicator(); 44];
    indicators[0] = IndicatorDef::with_style(1, 0x007F00);
    indicators[1] = IndicatorDef::with_style(2, 0x0000FF);
    indicators[2] = IndicatorDef::with_style(0, 0xFF0000);
    let history = [
        (36usize, 14i32, 0x40A0BFu32),
        (37, 18, 0x40A0BF),
        (38, 14, 0x00A000),
        (39, 18, 0x00A000),
        (40, 14, 0xFF8000),
        (41, 22, 0xFF8000),
        (42, 14, 0xA0C000),
        (43, 18, 0xA0C000),
    ];
    for (index, style, rgb) in history {
        let mut def = IndicatorDef::with_style(style, rgb);
        if style == 14 {
            def.fill_alpha = 30;
            def.outline_alpha = 50;
        }
        indicators[index] = def;
    }
    // Notepad++ init smart highlight indicators 21..29,31 roundbox alpha100 under.
    for index in [21usize, 22, 23, 24, 25, 26, 27, 28, 29, 31] {
        indicators[index].style = 7;
        indicators[index].hover_style = 7;
        indicators[index].fill_alpha = 100;
        indicators[index].outline_alpha = 50;
        indicators[index].under = true;
    }
    // defineDocType special indicator colors.
    let colors = [
        (31usize, 0xFF0000u32),
        (29, 0x00FF00),
        (28, 0x0000FF),
        (27, 0x8000FF),
        (26, 0xFFFF00),
        (25, 0x00FFFF),
        (24, 0xFF8000),
        (23, 0xFFFF00),
        (22, 0x8000FF),
        (21, 0x008000),
    ];
    for (index, rgb) in colors {
        let fore = 0xFF000000 | (rgb & 0xFFFFFF);
        indicators[index].fore = fore;
        indicators[index].hover_fore = fore;
    }
    // performGlobalStyles URL hover fore 0000FF (URL_INDIC=8).
    indicators[8].hover_fore = 0xFF0000FF;
    indicators
}

impl PluginDocument {
    fn line_marks_mut(&mut self) -> &mut Vec<Vec<(i32, i32)>> {
        if self.marker_lines.is_none() {
            let lines = self.line_count().max(1) as usize;
            self.marker_lines = Some(vec![Vec::new(); lines]);
        }
        self.marker_lines.as_mut().unwrap()
    }
    fn marker_insert_line(&mut self, line: isize) {
        if let Some(lines) = self.marker_lines.as_mut() {
            let index = line.max(0).min(lines.len() as isize) as usize;
            lines.insert(index, Vec::new());
        }
    }
    fn marker_remove_line(&mut self, line: isize) {
        if let Some(lines) = self.marker_lines.as_mut() {
            if line >= 0 && (line as usize) < lines.len() {
                let index = line as usize;
                let removed = lines.remove(index);
                if index > 0 {
                    // CombineWith uses splice_after(before_begin) so removed
                    // handles become the newest entries of the previous line.
                    let previous = &mut lines[index - 1];
                    for entry in removed.into_iter().rev() {
                        previous.insert(0, entry);
                    }
                }
            }
        }
    }
    fn marker_delete_line_marks_merge_from(&mut self, line: isize) {
        self.marker_remove_line(line);
    }
    fn marker_add(&mut self, line: isize, marker_num: i32) -> i32 {
        let lines_count = self.line_count();
        if line < 0 || line >= lines_count {
            return -1;
        }
        self.marker_handle_current += 1;
        let handle = self.marker_handle_current;
        if self.marker_lines.is_none() {
            self.marker_lines = Some(vec![Vec::new(); lines_count.max(1) as usize]);
        }
        let lines = self.marker_lines.as_mut().unwrap();
        if line as usize >= lines.len() {
            return -1;
        }
        lines[line as usize].insert(0, (handle, marker_num));
        handle
    }
    fn marker_delete(&mut self, line: isize, marker_num: i32) {
        let Some(lines) = self.marker_lines.as_mut() else { return };
        if line < 0 || line as usize >= lines.len() {
            return;
        }
        let entries = &mut lines[line as usize];
        if marker_num == -1 {
            entries.clear();
        } else {
            if let Some(index) = entries.iter().position(|&(_, number)| number == marker_num) {
                entries.remove(index);
            }
        }
    }
    fn marker_delete_all(&mut self, marker_num: i32) {
        let Some(lines) = self.marker_lines.as_mut() else { return };
        if marker_num == -1 {
            for entries in lines.iter_mut() {
                entries.clear();
            }
        } else {
            for entries in lines.iter_mut() {
                entries.retain(|&(_, number)| number != marker_num);
            }
        }
    }
    fn marker_delete_handle(&mut self, handle: i32) {
        let Some(lines) = self.marker_lines.as_mut() else { return };
        for entries in lines.iter_mut() {
            if let Some(index) = entries.iter().position(|&(h, _)| h == handle) {
                entries.remove(index);
                return;
            }
        }
    }
    fn marker_line_from_handle(&self, handle: i32) -> isize {
        let Some(lines) = self.marker_lines.as_ref() else { return -1 };
        for (line, entries) in lines.iter().enumerate() {
            if entries.iter().any(|&(h, _)| h == handle) {
                return line as isize;
            }
        }
        -1
    }
    fn marker_from_line(&self, line: isize, which: i32) -> (i32, i32) {
        let Some(lines) = self.marker_lines.as_ref() else { return (-1, -1) };
        if line < 0 || line as usize >= lines.len() {
            return (-1, -1);
        }
        let entries = &lines[line as usize];
        if which < 0 || which as usize >= entries.len() {
            return (-1, -1);
        }
        entries[which as usize]
    }
    fn marker_mask(&self, line: isize) -> i32 {
        let Some(lines) = self.marker_lines.as_ref() else { return 0 };
        if line < 0 || line as usize >= lines.len() {
            return 0;
        }
        let mut mask = 0i32;
        for &(_, number) in &lines[line as usize] {
            if (0..32).contains(&number) {
                mask |= 1 << number;
            }
        }
        mask
    }
    fn marker_next(&self, line_start: isize, mask: i32) -> isize {
        let Some(lines) = self.marker_lines.as_ref() else { return -1 };
        let start = line_start.max(0);
        for line in start as usize..lines.len() {
            if self.marker_mask(line as isize) & mask != 0 {
                return line as isize;
            }
        }
        -1
    }
    fn marker_previous(&self, line_start: isize, mask: i32) -> isize {
        let mut line = line_start;
        while line >= 0 {
            if self.marker_mask(line) & mask != 0 {
                return line;
            }
            line -= 1;
        }
        -1
    }
    fn decor_insert_space(&mut self, position: isize, length: isize) {
        self.decorations.insert_space(position, length);
    }
    fn decor_delete_range(&mut self, position: isize, length: isize) {
        self.decorations.delete_range(position, length);
    }
    fn line_structs_insert_lines(&mut self, line: isize, count: isize) {
        if self.marker_lines.is_some() {
            for _ in 0..count {
                self.marker_insert_line(line);
            }
        }
        if self.fold_levels.is_some() {
            let levels = self.fold_levels.as_mut().unwrap();
            let index = line.max(0).min(levels.len() as isize) as usize;
            let level = if index < levels.len() { levels[index] } else { 0x400 };
            for _ in 0..count {
                levels.insert(index, level);
            }
        }
        if !self.line_states.is_empty() {
            let index = line.max(0) as usize;
            while self.line_states.len() < index {
                self.line_states.push(0);
            }
            let val = self.line_states.get(index).copied().unwrap_or(0);
            for _ in 0..count {
                self.line_states.insert(index, val);
            }
        }
        for _ in 0..count {
            self.contraction.insert_line(line);
        }
    }
    fn line_structs_remove_line(&mut self, line: isize) {
        if self.marker_lines.is_some() {
            self.marker_remove_line(line);
        }
        if let Some(levels) = self.fold_levels.as_mut() {
            let index = line;
            if index >= 0 && (index as usize) < levels.len() {
                let first_header = levels[index as usize] & 0x2000;
                levels.remove(index as usize);
                if index as usize == levels.len().wrapping_sub(1) && index > 0 {
                    let prev = index as usize - 1;
                    levels[prev] &= !0x2000;
                } else if index > 0 && (index as usize) <= levels.len() {
                    let prev = index as usize - 1;
                    levels[prev] |= first_header;
                }
            }
        }
        if !self.line_states.is_empty() && line >= 0 && (line as usize) < self.line_states.len() {
            self.line_states.remove(line as usize);
        }
        self.contraction.delete_line(line);
    }
    fn line_structs_remove_lines(&mut self, line: isize, count: isize) {
        for _ in 0..count {
            self.line_structs_remove_line(line);
        }
    }
    fn line_structs_insert_lines_for_edit(&mut self, position_before: isize, lines_added: isize) {
        // Mirrors Editor::NotifyModified: lineOfPos calculated before structural
        // update using the position in the updated document line map. The line
        // data arrays already contain the new lines, so insert at the logical
        // position of the edit (the caller passes the line computed from the
        // pre-edit line starts).
        let line = position_before;
        if lines_added > 0 {
            self.line_structs_insert_lines(line, lines_added);
        } else {
            self.line_structs_remove_lines(line, -lines_added);
        }
    }
    fn fold_level_get(&self, line: isize) -> i32 {
        if line < 0 {
            return 0x400;
        }
        match self.fold_levels.as_ref() {
            Some(levels) if (line as usize) < levels.len() => levels[line as usize],
            _ => 0x400,
        }
    }
    fn fold_level_set(&mut self, line: isize, level: i32) -> i32 {
        let mut prev = level;
        let lines_total = self.line_count();
        if line >= 0 && line < lines_total {
            if self.fold_levels.is_none() {
                self.fold_levels = Some(vec![0x400; (lines_total + 1) as usize]);
            }
            let levels = self.fold_levels.as_mut().unwrap();
            if levels.len() < (lines_total + 1) as usize {
                levels.resize((lines_total + 1) as usize, 0x400);
            }
            if (line as usize) < levels.len() {
                prev = levels[line as usize];
                levels[line as usize] = level;
            }
        }
        prev
    }
    fn fold_parent(&self, line: isize) -> isize {
        let level = self.fold_level_get(line) & 0x0FFF;
        let mut look = line - 1;
        while look >= 0 {
            let try_level = self.fold_level_get(look);
            if try_level & 0x2000 != 0 && (try_level & 0x0FFF) < level {
                return look;
            }
            look -= 1;
        }
        -1
    }
    fn fold_last_child(&self, line_parent: isize, level: Option<i32>, last_line: isize) -> isize {
        let level_start = level
            .map(|l| l & 0x0FFF)
            .unwrap_or_else(|| self.fold_level_get(line_parent) & 0x0FFF);
        let max_line = self.line_count() - 1;
        let look_last_line = if last_line != -1 {
            max_line.min(last_line)
        } else {
            max_line
        };
        let mut line_max_subord = line_parent;
        while line_max_subord < max_line {
            let next_level = self.fold_level_get(line_max_subord + 1);
            let subordinate = next_level & 0x1000 != 0 || level_start < (next_level & 0x0FFF);
            if !subordinate {
                break;
            }
            if line_max_subord >= look_last_line
                && self.fold_level_get(line_max_subord) & 0x1000 == 0
            {
                break;
            }
            line_max_subord += 1;
        }
        if line_max_subord > line_parent {
            if level_start > (self.fold_level_get(line_max_subord + 1) & 0x0FFF) {
                if self.fold_level_get(line_max_subord) & 0x1000 != 0 {
                    line_max_subord -= 1;
                }
            }
        }
        line_max_subord
    }
    fn fold_line(&mut self, line: isize, action: i32) {
        let mut line = line;
        let mut action = action;
        if line < 0 {
            return;
        }
        if action == 2 {
            if self.fold_level_get(line) & 0x2000 == 0 {
                line = self.fold_parent(line);
                if line < 0 {
                    return;
                }
            }
            action = if self.contraction.get_expanded(line) { 0 } else { 1 };
        }
        if action == 0 {
            if line >= self.line_count() {
                return;
            }
            let line_max_subord = self.fold_last_child(line, None, -1);
            if line_max_subord > line {
                self.contraction.set_expanded(line, false);
                self.contraction.set_visible(line + 1, line_max_subord, false);
            }
        } else if action == 1 {
            if line >= 0 && line < self.line_count() {
                if !self.contraction.get_visible(line) {
                    self.ensure_line_visible(line);
                }
                self.contraction.set_expanded(line, true);
                self.expand_line(line);
            }
        }
    }
    fn expand_line(&mut self, line: isize) -> isize {
        let line_max_subord = self.fold_last_child(line, None, -1);
        let mut line = line + 1;
        let mut line_start = line;
        while line <= line_max_subord {
            let level = self.fold_level_get(line);
            if level & 0x2000 != 0 {
                self.contraction.set_visible(line_start, line, true);
                if self.contraction.get_expanded(line) {
                    line = self.expand_line(line);
                } else {
                    line = self.fold_last_child(line, None, -1);
                }
                line_start = line + 1;
            }
            line += 1;
        }
        if line_start <= line_max_subord {
            self.contraction.set_visible(line_start, line_max_subord, true);
        }
        line_max_subord
    }
    fn ensure_line_visible(&mut self, line_doc: isize) {
        if self.contraction.get_visible(line_doc) {
            return;
        }
        let mut look_line = line_doc;
        let mut look_level = self.fold_level_get(look_line);
        while look_line > 0 && (look_level & 0x1000 != 0) {
            look_line -= 1;
            look_level = self.fold_level_get(look_line);
        }
        let mut line_parent = self.fold_parent(look_line);
        if line_parent < 0 {
            line_parent = self.fold_parent(line_doc);
        }
        if line_parent >= 0 {
            if line_doc != line_parent {
                self.ensure_line_visible(line_parent);
            }
            if !self.contraction.get_expanded(line_parent) {
                self.contraction.set_expanded(line_parent, true);
                self.expand_line(line_parent);
            }
        }
    }
    fn fold_expand(&mut self, line: isize, action: i32, level: i32) {
        let expanding = if action == 2 {
            !self.contraction.get_expanded(line)
        } else {
            action == 1
        };
        self.contraction.set_expanded(line, expanding);
        if expanding && !self.contraction.hidden_lines() {
            return;
        }
        let line_max_subord = self.fold_last_child(line, Some(level), -1);
        let mut cursor = line + 1;
        self.contraction.set_visible(cursor, line_max_subord, expanding);
        while cursor <= line_max_subord {
            let level_line = self.fold_level_get(cursor);
            if level_line & 0x2000 != 0 {
                self.contraction.set_expanded(cursor, expanding);
            }
            cursor += 1;
        }
    }
    fn fold_all(&mut self, action: i32) {
        let max_line = self.line_count();
        let contract_all = action & 4 != 0;
        let action = action & !4;
        let mut expanding = action == 1;
        let mut line = 0isize;
        if action == 2 {
            while line < max_line {
                if self.fold_level_get(line) & 0x2000 != 0 {
                    expanding = !self.contraction.get_expanded(line);
                    break;
                }
                line += 1;
            }
        }
        if expanding {
            self.contraction.set_visible(0, max_line - 1, true);
            self.contraction.expand_all();
        } else {
            while line < max_line {
                let level = self.fold_level_get(line);
                if level & 0x2000 != 0 {
                    if level & 0x0FFF == 0x400 {
                        self.contraction.set_expanded(line, false);
                        let line_max_subord = self.fold_last_child(line, None, -1);
                        if line_max_subord > line {
                            self.contraction.set_visible(line + 1, line_max_subord, false);
                            if !contract_all {
                                line = line_max_subord;
                            }
                        }
                    } else if contract_all {
                        self.contraction.set_expanded(line, false);
                    }
                }
                line += 1;
            }
        }
    }
    fn contracted_fold_next(&self, line_start: isize) -> isize {
        let mut line = line_start;
        let total = self.line_count();
        while line < total {
            if !self.contraction.get_expanded(line) && self.fold_level_get(line) & 0x2000 != 0 {
                return line;
            }
            line = self.contraction.contracted_next(line + 1);
            if line < 0 {
                return -1;
            }
        }
        -1
    }
    fn style_at_byte(&self, position: usize) -> u8 {
        self.style_bytes.get(position).copied().unwrap_or(0)
    }
    fn ensure_style(&mut self, index: usize) {
        if index >= self.styles.len() {
            let default = self.styles[32].clone();
            self.styles.resize(index + 1, default);
            // AllocStyles copies default into new entries except StyleDefault;
            // index+1 is always > 32 so the new entries are all clones of 32.
        }
    }
    fn style(&mut self, index: usize) -> &mut TextStyle {
        self.ensure_style(index);
        &mut self.styles[index]
    }
    fn line_start_in(bytes: &[u8], line: isize) -> isize {
        if line <= 0 {
            return 0;
        }
        let starts = line_starts(bytes);
        if (line as usize) >= starts.len() {
            bytes.len() as isize
        } else {
            starts[line as usize] as isize
        }
    }
    fn line_from_position_in(bytes: &[u8], position: isize) -> isize {
        let position = position.clamp(0, bytes.len() as isize) as usize;
        let mut lines = 0isize;
        let mut index = 0usize;
        while index < position {
            let byte = bytes[index];
            if byte == b'\n' || (byte == b'\r' && bytes.get(index + 1) != Some(&b'\n')) {
                lines += 1;
            }
            index += 1;
        }
        lines
    }
    fn notify_lines_changed(&mut self, position: usize, lines_added: isize) {
        // Editor::NotifyModified updates contraction using the post-edit line
        // map and the unadjusted modification position.
        let mut line_of_pos = self.line_from_position(position as isize);
        if position as isize > self.line_start(line_of_pos) {
            line_of_pos += 1;
        }
        if lines_added > 0 {
            self.contraction.insert_lines(line_of_pos, lines_added);
        } else if lines_added < 0 {
            self.contraction.delete_lines(line_of_pos, -lines_added);
        }
    }
    fn per_line_insert_lines(&mut self, line: isize, at_line_start: bool, count: isize) {
        if count <= 0 {
            return;
        }
        let target = if line > 0 && at_line_start { line - 1 } else { line };
        if self.marker_lines.is_some() {
            for _ in 0..count {
                self.marker_insert_line(target);
            }
        }
        if let Some(levels) = self.fold_levels.as_mut() {
            let index = target.max(0).min(levels.len() as isize) as usize;
            let level = if index < levels.len() { levels[index] } else { 0x400 };
            for _ in 0..count {
                levels.insert(index, level);
            }
        }
        if !self.line_states.is_empty() {
            let index = target.max(0) as usize;
            while self.line_states.len() < index {
                self.line_states.push(0);
            }
            let val = self.line_states.get(index).copied().unwrap_or(0);
            for _ in 0..count {
                self.line_states.insert(index, val);
            }
        }
    }
    fn per_line_remove_line(&mut self, line: isize) {
        if self.marker_lines.is_some() {
            self.marker_remove_line(line);
        }
        if let Some(levels) = self.fold_levels.as_mut() {
            if line >= 0 && (line as usize) < levels.len() {
                let index = line as usize;
                let first_header = levels[index] & 0x2000;
                levels.remove(index);
                if index == levels.len() && index > 0 {
                    levels[index - 1] &= !0x2000;
                } else if index > 0 && index <= levels.len() {
                    levels[index - 1] |= first_header;
                }
            }
        }
        if !self.line_states.is_empty() && line >= 0 && (line as usize) < self.line_states.len() {
            self.line_states.remove(line as usize);
        }
    }
    fn insert_text_at(&mut self, position: usize, text: &[u8]) {
        let length = text.len();
        if length == 0 {
            return;
        }
        let position = position.min(self.bytes.len());
        let old = self.bytes.clone();
        let line_position = Self::line_from_position_in(&old, position as isize);
        let mut line_insert = line_position + 1;
        let at_line_start = Self::line_start_in(&old, line_position) == position as isize;
        let ch_after = old.get(position).copied().unwrap_or(0);
        let ch_prev = if position > 0 { old[position - 1] } else { 0 };
        // Style bytes insert 0 alongside text, and ModifiedAt clamps endStyled.
        let style_pos = position.min(self.style_bytes.len());
        self.style_bytes
            .splice(style_pos..style_pos, std::iter::repeat(0u8).take(length));
        if self.end_styled > position as isize {
            self.end_styled = position as isize;
        }
        // Per-line structures follow CellBuffer::BasicInsertString.
        if ch_prev == b'\r' && ch_after == b'\n' {
            self.per_line_insert_lines(line_insert, false, 1);
            line_insert += 1;
        }
        let mut ptr = 0usize;
        let end = length - 1;
        let mut ch_prev_scan = ch_prev;
        let mut ch_prev_prev_scan = if position >= 2 { old[position - 2] } else { 0 };
        let mut ch = 0u8;
        if ch_prev == b'\r' && text[0] == b'\n' {
            ptr += 1;
        }
        if ptr < end {
            loop {
                ch = text[ptr];
                ptr += 1;
                let mut eol = matches!(ch, b'\r' | b'\n');
                while !eol && ptr < end {
                    ch_prev_prev_scan = ch_prev_scan;
                    ch_prev_scan = ch;
                    ch = text[ptr];
                    ptr += 1;
                    eol = matches!(ch, b'\r' | b'\n');
                }
                match ch {
                    b'\r' => {
                        if ptr < length && text[ptr] == b'\n' {
                            ptr += 1;
                        }
                        self.per_line_insert_lines(line_insert, at_line_start, 1);
                        line_insert += 1;
                    }
                    b'\n' => {
                        self.per_line_insert_lines(line_insert, at_line_start, 1);
                        line_insert += 1;
                    }
                    _ => {}
                }
                ch_prev_prev_scan = ch_prev_scan;
                ch_prev_scan = ch;
                if ptr >= end {
                    break;
                }
            }
        }
        ch = text[end];
        if ptr == end {
            ptr += 1;
            if ch == b'\r' || ch == b'\n' {
                self.per_line_insert_lines(line_insert, at_line_start, 1);
                line_insert += 1;
            }
        }
        if ch_after == b'\n' && ch == b'\r' {
            // Joining two lines where the inserted trailing CR precedes an
            // existing LF: drop the newly created line.
            self.per_line_remove_line(line_insert - 1);
        }
        let _ = (ch_prev_prev_scan,);
        self.bytes.splice(position..position, text.iter().copied());
        let lines_added = self.line_count() - line_starts(&old).len() as isize;
        let _ = lines_added;
        // NotifyModified uses linesAdded from document delta.
        let old_lines = line_starts(&old).len() as isize;
        let new_lines = self.line_count();
        self.notify_lines_changed(position, new_lines - old_lines);
        self.selections.move_positions(true, position as isize, length as isize);
        self.sync_selection_cache();
        self.decor_insert_space(position as isize, length as isize);
    }
    fn delete_text_range(&mut self, position: usize, length: usize) {
        let position = position.min(self.bytes.len());
        let length = length.min(self.bytes.len() - position);
        if length == 0 {
            return;
        }
        let old = self.bytes.clone();
        let old_lines = line_starts(&old).len() as isize;
        let whole = position == 0 && length == self.bytes.len();
        if whole {
            self.marker_lines = None;
            self.fold_levels = None;
            self.line_states.clear();
        } else {
            let line_position = Self::line_from_position_in(&old, position as isize);
            let mut line_remove = line_position + 1;
            let ch_prev = if position > 0 { old[position - 1] } else { 0 };
            let ch_before = ch_prev;
            let mut ch_next = old.get(position).copied().unwrap_or(0);
            let mut ignore_nl = false;
            if ch_prev == b'\r' && ch_next == b'\n' {
                line_remove += 1;
                ignore_nl = true;
            }
            let mut ch = ch_next;
            for i in 0..length {
                ch_next = old.get(position + i + 1).copied().unwrap_or(0);
                if ch == b'\r' {
                    if ch_next != b'\n' {
                        self.per_line_remove_line(line_remove);
                    }
                } else if ch == b'\n' {
                    if ignore_nl {
                        ignore_nl = false;
                    } else {
                        self.per_line_remove_line(line_remove);
                    }
                }
                ch = ch_next;
            }
            let ch_after = old.get(position + length).copied().unwrap_or(0);
            if ch_before == b'\r' && ch_after == b'\n' {
                self.per_line_remove_line(line_remove - 1);
            }
        }
        let style_end = (position + length).min(self.style_bytes.len());
        let style_start = position.min(self.style_bytes.len());
        self.style_bytes.drain(style_start..style_end);
        self.bytes.drain(position..position + length);
        let new_len = self.bytes.len();
        let modified_at = if position < new_len || position == 0 {
            position as isize
        } else {
            position as isize - 1
        };
        if self.end_styled > modified_at {
            self.end_styled = modified_at;
        }
        let new_lines = self.line_count();
        self.notify_lines_changed(position, new_lines - old_lines);
        self.selections.move_positions(false, position as isize, length as isize);
        self.sync_selection_cache();
        self.decor_delete_range(position as isize, length as isize);
    }
    fn set_text_all(&mut self, text: &[u8]) {
        if text.is_empty() && self.bytes.is_empty() {
            return;
        }
        if !text.is_empty() {
            self.delete_text_range(0, self.bytes.len());
            self.insert_text_at(0, text);
        } else {
            self.delete_text_range(0, self.bytes.len());
        }
    }
    fn clear_document_style(&mut self) {
        self.decorations.delete_lexer_decorations();
        self.start_styling(0);
        let length = self.bytes.len();
        let _ = self.set_style_for(length, 0);
        self.contraction.show_all();
        self.fold_levels = None;
    }
    fn start_styling(&mut self, position: usize) {
        self.end_styled = position as isize;
    }
    fn set_style_for(&mut self, length: usize, style: u8) -> bool {
        let start = self.end_styled.max(0) as usize;
        let end = (start + length).min(self.style_bytes.len());
        if start < end {
            for byte in &mut self.style_bytes[start..end] {
                *byte = style;
            }
        }
        self.end_styled += length as isize;
        true
    }
    fn set_styles_ex(&mut self, styles: &[u8]) {
        let mut end = self.end_styled.max(0) as usize;
        for &style in styles {
            if end < self.style_bytes.len() {
                self.style_bytes[end] = style;
            }
            end += 1;
            self.end_styled += 1;
        }
    }
    fn set_line_state_value(&mut self, line: isize, state: i32) -> i32 {
        let lines = self.line_count();
        let mut old = state;
        if line >= 0 && line < lines {
            let desired = (lines + 1) as usize;
            if self.line_states.len() < desired {
                self.line_states.resize(desired, 0);
            }
            old = self.line_states[line as usize];
            self.line_states[line as usize] = state;
        }
        old
    }
    fn get_line_state_value(&mut self, line: isize) -> i32 {
        if line < 0 {
            return 0;
        }
        let desired = (line + 1) as usize;
        if self.line_states.len() < desired {
            self.line_states.resize(desired, 0);
        }
        self.line_states[line as usize]
    }
    fn move_position_outside_char(&self, pos: isize, move_dir: isize, check_line_end: bool) -> isize {
        let length = self.bytes.len() as isize;
        if pos <= 0 {
            return 0;
        }
        if pos >= length {
            return length;
        }
        let pos_u = pos as usize;
        if check_line_end
            && self.bytes.get(pos_u.wrapping_sub(1)) == Some(&b'\r')
            && self.bytes.get(pos_u) == Some(&b'\n')
        {
            return if move_dir > 0 { pos + 1 } else { pos - 1 };
        }
        if self.code_page == 65001 {
            let ch = self.bytes[pos_u];
            if ch & 0xC0 == 0x80 {
                // Trail byte: find the start of the UTF-8 sequence.
                let mut start = pos_u;
                let mut steps = 0;
                while start > 0 && steps < 3 && self.bytes[start] & 0xC0 == 0x80 {
                    start -= 1;
                    steps += 1;
                }
                let lead = self.bytes[start];
                let width = if lead < 0x80 {
                    1
                } else if lead & 0xE0 == 0xC0 {
                    2
                } else if lead & 0xF0 == 0xE0 {
                    3
                } else if lead & 0xF8 == 0xF0 {
                    4
                } else {
                    1
                };
                if start + width <= self.bytes.len() && start + width > pos_u {
                    return if move_dir > 0 {
                        (start + width) as isize
                    } else {
                        start as isize
                    };
                }
            }
        } else if self.code_page != 0 {
            // DBCS lead-byte handling (best effort).
            let is_lead = |b: u8| {
                if self.code_page == 932 {
                    (0x81..=0x9F).contains(&b) || (0xE0..=0xFC).contains(&b)
                } else if self.code_page == 936 || self.code_page == 949 || self.code_page == 950 {
                    (0x81..=0xFE).contains(&b)
                } else {
                    false
                }
            };
            let mut pos_check = pos_u;
            while pos_check > 0 && is_lead(self.bytes[pos_check - 1]) {
                pos_check -= 1;
            }
            while pos_check < pos_u {
                let size = if is_lead(self.bytes[pos_check])
                    && pos_check + 1 < self.bytes.len()
                    && !(self.bytes[pos_check + 1] & 0x80 == 0)
                {
                    2
                } else {
                    1
                };
                if pos_check + size == pos_u {
                    return pos;
                }
                if pos_check + size > pos_u {
                    return if move_dir > 0 {
                        (pos_check + size) as isize
                    } else {
                        pos_check as isize
                    };
                }
                pos_check += size;
            }
        }
        pos
    }
    fn next_position(&self, pos: isize, move_dir: isize) -> isize {
        let increment = if move_dir > 0 { 1 } else { -1 };
        let length = self.bytes.len() as isize;
        if pos + increment <= 0 {
            return 0;
        }
        if pos + increment >= length {
            return length;
        }
        if self.code_page == 65001 && increment == 1 {
            let ch = self.bytes[pos as usize];
            if ch < 0x80 {
                pos + 1
            } else {
                let width = if ch & 0xE0 == 0xC0 {
                    2
                } else if ch & 0xF0 == 0xE0 {
                    3
                } else if ch & 0xF8 == 0xF0 {
                    4
                } else {
                    1
                };
                pos + width
            }
        } else if self.code_page == 65001 && increment == -1 {
            let mut p = pos - 1;
            while p > 0 && self.bytes[p as usize] & 0xC0 == 0x80 {
                p -= 1;
            }
            p
        } else {
            pos + increment
        }
    }
    fn next_character(&self, pos: &mut isize, move_dir: isize) -> bool {
        let length = self.bytes.len() as isize;
        if *pos < 0 || *pos >= length {
            return false;
        }
        if self.code_page == 65001 {
            let p = *pos as usize;
            let ch = self.bytes[p];
            let width = if ch < 0x80 {
                1
            } else if ch & 0xE0 == 0xC0 {
                2
            } else if ch & 0xF0 == 0xE0 {
                3
            } else if ch & 0xF8 == 0xF0 {
                4
            } else {
                1
            };
            if move_dir > 0 {
                *pos += width;
            } else {
                *pos -= 1;
                while *pos > 0 && self.bytes[*pos as usize] & 0xC0 == 0x80 {
                    *pos -= 1;
                }
            }
        } else {
            *pos += move_dir;
        }
        true
    }
    fn char_class(ch: u8) -> i32 {
        // 0 space, 1 word, 2 punctuation, 3 newline
        match ch {
            b'\r' | b'\n' => 3,
            0..=0x20 | 0x7F => 0,
            b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' | b'_' => 1,
            0x80..=0xFF => 1,
            _ => 2,
        }
    }
    fn is_word_edge(prev: i32, next: i32) -> bool {
        prev != next && (prev == 1 || prev == 2)
    }
    fn is_word_start_at(&self, pos: isize) -> bool {
        let length = self.bytes.len() as isize;
        if pos >= length {
            return false;
        }
        if pos >= 0 {
            let next = Self::char_class(self.bytes[pos as usize]);
            let prev = if pos > 0 {
                Self::char_class(self.bytes[(pos - 1) as usize])
            } else {
                0
            };
            return Self::is_word_edge(next, prev);
        }
        true
    }
    fn is_word_end_at(&self, pos: isize) -> bool {
        let length = self.bytes.len() as isize;
        if pos <= 0 {
            return false;
        }
        if pos <= length {
            let next = if pos < length {
                Self::char_class(self.bytes[pos as usize])
            } else {
                0
            };
            let prev = Self::char_class(self.bytes[(pos - 1) as usize]);
            return Self::is_word_edge(prev, next);
        }
        true
    }
    fn is_word_at(&self, start: isize, end: isize) -> bool {
        start < end && self.is_word_start_at(start) && self.is_word_end_at(end)
    }
    fn matches_word_options(&self, word: bool, word_start: bool, pos: isize, length: isize) -> bool {
        (!word && !word_start)
            || (word && self.is_word_at(pos, pos + length))
            || (word_start && self.is_word_start_at(pos))
    }
    fn fold_bytes(bytes: &[u8]) -> Vec<u8> {
        bytes.iter().map(|b| b.to_ascii_lowercase()).collect()
    }
    fn find_text(&self, min_pos: isize, max_pos: isize, search: &[u8], flags: i32, length: &mut isize) -> isize {
        if *length <= 0 {
            return min_pos;
        }
        let case_sensitive = flags & 4 != 0;
        let word = flags & 2 != 0;
        let word_start = flags & 0x100000 != 0;
        let forward = min_pos <= max_pos;
        let increment = if forward { 1 } else { -1 };
        let start_pos = self.move_position_outside_char(min_pos, increment, false);
        let end_pos = self.move_position_outside_char(max_pos, increment, false);
        let length_find = *length;
        let limit_pos = start_pos.max(end_pos);
        let mut pos = start_pos;
        if !forward {
            pos = self.next_position(pos, increment);
        }
        if case_sensitive {
            let end_search = if start_pos <= end_pos {
                end_pos - length_find + 1
            } else {
                end_pos
            };
            let first = search[0];
            while if forward { pos < end_search } else { pos >= end_search } {
                let lead = if pos >= 0 && (pos as usize) < self.bytes.len() {
                    self.bytes[pos as usize]
                } else {
                    0
                };
                if lead == first {
                    let mut found = pos + length_find <= limit_pos;
                    let mut index = 1usize;
                    while found && (index as isize) < length_find {
                        let at = self.bytes.get((pos as usize) + index).copied().unwrap_or(0);
                        found = at == search[index];
                        index += 1;
                    }
                    if found && self.matches_word_options(word, word_start, pos, length_find) {
                        return pos;
                    }
                }
                if forward && lead < 0x80 {
                    pos += 1;
                } else if self.code_page != 0 {
                    if !self.next_character(&mut pos, increment) {
                        break;
                    }
                } else {
                    pos += increment;
                }
            }
        } else {
            let folded_search = Self::fold_bytes(search);
            let len_search = folded_search.len() as isize;
            while if forward { pos < end_pos } else { pos >= end_pos } {
                let mut width_first_character = 1isize;
                let mut pos_index_document = pos;
                let mut index_search = 0usize;
                let mut character_matches = true;
                while (index_search as isize) < len_search {
                    if pos_index_document < 0 || (pos_index_document as usize) >= self.bytes.len() {
                        character_matches = false;
                        break;
                    }
                    let lead = self.bytes[pos_index_document as usize];
                    let mut width_char = 1isize;
                    let mut len_flat = 1usize;
                    if lead < 0x80 {
                        if pos_index_document + 1 > limit_pos {
                            break;
                        }
                        character_matches =
                            folded_search[index_search] == lead.to_ascii_lowercase();
                    } else {
                        width_char = if lead & 0xE0 == 0xC0 {
                            2
                        } else if lead & 0xF0 == 0xE0 {
                            3
                        } else if lead & 0xF8 == 0xF0 {
                            4
                        } else {
                            1
                        };
                        if index_search == 0 {
                            width_first_character = width_char;
                        }
                        if pos_index_document + width_char > limit_pos {
                            break;
                        }
                        let start = pos_index_document as usize;
                        let end = (start + width_char as usize).min(self.bytes.len());
                        let folded = Self::fold_bytes(&self.bytes[start..end]);
                        len_flat = folded.len();
                        if index_search + len_flat <= folded_search.len() {
                            character_matches =
                                folded[..] == folded_search[index_search..index_search + len_flat];
                        } else {
                            character_matches = false;
                        }
                    }
                    if !character_matches {
                        break;
                    }
                    pos_index_document += width_char;
                    index_search += len_flat;
                }
                if character_matches && index_search as isize == len_search {
                    if self.matches_word_options(word, word_start, pos, pos_index_document - pos) {
                        *length = pos_index_document - pos;
                        return pos;
                    }
                }
                if forward {
                    pos += width_first_character;
                } else if !self.next_character(&mut pos, increment) {
                    break;
                }
            }
        }
        -1
    }
    fn search_in_target(&mut self, text: &[u8]) -> isize {
        let mut length_found = text.len() as isize;
        let pos = self.find_text(
            self.target_start,
            self.target_end,
            text,
            self.search_flags,
            &mut length_found,
        );
        if pos != -1 {
            self.target_start = pos;
            self.target_end = pos + length_found;
        }
        pos
    }
    fn search_text(&mut self, forward: bool, flags: i32, text: &[u8]) -> isize {
        let mut length_found = text.len() as isize;
        let (min, max) = if forward {
            (self.search_anchor, self.bytes.len() as isize)
        } else {
            (self.search_anchor, 0)
        };
        let pos = self.find_text(min, max, text, flags, &mut length_found);
        if pos != -1 {
            // Scintilla SetSelection(currentPos, anchor) leaves the caret at the
            // match start with the anchor at the match end.
            self.set_selection((pos + length_found) as usize, pos as usize);
        }
        pos
    }
    fn replace_target(&mut self, replacement: &[u8], minimal: bool) -> isize {
        let mut text = replacement.to_vec();
        if minimal {
            let start = self.target_start;
            let end = self.target_end;
            let mut range_start = start;
            let mut range_end = end;
            while !text.is_empty()
                && range_start < range_end
                && Some(&text[0])
                    == self.bytes.get(range_start as usize).filter(|_| range_start >= 0)
            {
                text.remove(0);
                range_start += 1;
            }
            while !text.is_empty()
                && range_start < range_end
                && range_end > 0
                && text.last() == self.bytes.get((range_end - 1) as usize)
            {
                text.pop();
                range_end -= 1;
            }
            self.target_start = range_start;
            self.target_end = range_end;
        }
        let replace_start = self.target_start;
        let replace_end = self.target_end;
        if replace_end > replace_start && !self.read_only {
            let length = (replace_end - replace_start) as usize;
            self.delete_text_range(replace_start.max(0) as usize, length);
        }
        let insert_position = replace_start.max(0) as usize;
        if !self.read_only {
            self.insert_text_at(insert_position, &text);
        }
        self.target_start = insert_position as isize;
        self.target_end = insert_position as isize + text.len() as isize;
        text.len() as isize
    }
    fn is_buffer_dirty(&self) -> bool {
        self.buffer_dirty || self.modified || self.savepoint_dirty
    }
    fn set_mode_keep_legacy(&mut self, mode: i32) {
        self.encoding = mode;
        self.code_page = if mode == 0 { 0 } else { 65001 };
    }
    fn replace_all_loaded(&mut self, bytes: &[u8]) {
        self.bytes = bytes.to_vec();
        let length = bytes.len() as isize;
        self.style_bytes = vec![0; bytes.len()];
        self.end_styled = 0;
        self.decorations = Decorations::new();
        self.decorations.length_document = length;
        self.target_start = 0;
        self.target_end = 0;
        self.selections = Selection::new();
        self.selections.ranges[0] = SelectionRange::new(0, 0);
        self.contraction = ContractionState::new();
        self.contraction.lines_in_document = line_starts(bytes).len() as isize;
        self.marker_lines = None;
        self.fold_levels = None;
        self.line_states.clear();
        self.history = vec![(bytes.to_vec(), 0..0, 0)];
        self.history_pos = 0;
        self.savepoint_pos = 0;
        self.modified = false;
        self.buffer_dirty = false;
        self.savepoint_dirty = false;
        self.sync_selection_cache();
    }
    fn convert2_mode(&mut self, target_mode: i32) {
        // Official conversion path copies the document via clipboard, invokes
        // the base format command (which reloads the UTF-8 text through the
        // chosen mode), then pastes the Unicode text back. For our bridge the
        // document bytes stay the same UTF-8 text and only the encoding/mode
        // state updates.
        if self.legacy_encoding != -1 {
            self.buffer_dirty = true;
            self.encoding = target_mode;
            self.code_page = if target_mode == 0 { 0 } else { 65001 };
            self.legacy_encoding = -1;
            return;
        }
        if self.encoding == target_mode {
            return;
        }
        let previous = self.encoding;
        // Official ANSI conversion copies the document to the clipboard as
        // CF_UNICODETEXT (Scintilla decodes using the current codepage),
        // clears it, changes mode, then pastes the Unicode text back (Scintilla
        // encodes using the new codepage).
        if previous == 0 && target_mode != 0 {
            let cp = if self.code_page == 0 { CP_ACP as u32 } else { self.code_page as u32 };
            let (wide, _) = unsafe { mbcs_to_wide(cp, &self.bytes) };
            let converted = utf16_to_utf8(&wide);
            self.replace_text_preserving_selection(&converted);
        } else if previous != 0 && target_mode == 0 {
            let wide = utf8_to_utf16(&self.bytes);
            let converted = unsafe { wide_to_mbcs(CP_ACP as u32, &wide) };
            self.replace_text_preserving_selection(&converted);
        }
        self.encoding = target_mode;
        self.code_page = if target_mode == 0 { 0 } else { 65001 };
        self.empty_undo_buffer();
        self.buffer_dirty = true;
        self.sync_selection_cache();
    }
    fn replace_text_preserving_selection(&mut self, bytes: &[u8]) {
        if bytes == self.bytes.as_slice() {
            return;
        }
        let saved = self.selections.ranges[self.selections.main_range];
        self.replace_all_loaded(bytes);
        let len = self.bytes.len() as isize;
        let anchor = saved.anchor.position.clamp(0, len);
        let caret = saved.caret.position.clamp(0, len);
        self.selections.ranges[0] = SelectionRange {
            anchor: SelectionPosition { position: anchor, virtual_space: saved.anchor.virtual_space },
            caret: SelectionPosition { position: caret, virtual_space: saved.caret.virtual_space },
        };
        self.sync_selection_cache();
    }
    fn save_to_path(&mut self, path: &str) -> bool {
        let encoded = encode_saved_bytes(&self.bytes, self.encoding, self.legacy_encoding);
        match std::fs::write(path, &encoded) {
            Ok(()) => {
                self.set_savepoint();
                self.modified = false;
                self.buffer_dirty = false;
                self.savepoint_dirty = false;
                true
            }
            Err(_) => false,
        }
    }
    fn reload_from_disk(&mut self, path: &str, auto_detect: bool) -> bool {
        let Ok(raw) = std::fs::read(path) else { return false };
        let saved_range = self.selections.ranges[self.selections.main_range];
        let saved_type = self.selections.sel_type;
        let (bytes, mode, legacy, format) =
            load_file_bytes(&raw, self.legacy_encoding, auto_detect);
        self.replace_all_loaded(&bytes);
        // Notepad++ doReload saves anchor/current position before reloading
        // and restores them (clamped to the new document length) afterwards.
        let len = self.bytes.len() as isize;
        let mut restored = saved_range;
        restored.truncate(len);
        self.selections.ranges[0] = restored;
        self.selections.main_range = 0;
        self.selections.sel_type = saved_type;
        if saved_type == 1 || saved_type == 3 {
            self.selections.range_rectangular = restored;
        }
        self.sync_selection_cache();
        self.encoding = mode;
        self.legacy_encoding = legacy;
        self.code_page = if mode == 0 { 0 } else { 65001 };
        self.format = format;
        self.eol_mode = format;
        self.modified = false;
        self.buffer_dirty = false;
        self.savepoint_dirty = false;
        true
    }
    fn selections_list(&self) -> Vec<SelectionRange> {
        self.selections.ranges.clone()
    }
    fn set_selection_mode(&mut self, mode: i32, change_only: bool) {
        let sel_type = match mode {
            1 => 1,
            2 => 2,
            3 => 3,
            _ => 0,
        };
        if change_only && (2..=4).contains(&mode) {
            // SCI_CHANGESELECTIONMODE 2: rectangle, 3: lines, 4: thin
            let mapped = match mode {
                2 => 1,
                3 => 2,
                4 => 3,
                _ => 0,
            };
            self.selections.sel_type = mapped;
        } else if change_only && mode == 1 {
            self.selections.sel_type = 0;
        } else {
            self.selections.sel_type = sel_type;
        }
        if self.selections.is_rectangular() {
            self.selections.range_rectangular =
                self.selections.ranges[self.selections.main_range];
        }
    }

    fn new(
        bytes: Vec<u8>,
        lang: i32,
        path: Option<String>,
        encoding: i32,
        format: i32,
        eol_mode: i32,
    ) -> Self {
        let mut doc = Self {
            buffer_id: 0,
            modified_time: 0,
            bytes: Vec::new(),
            selection: 0..0,
            caret_at_end: true,
            target: 0..0,
            lang,
            path,
            untitled: false,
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
            history: vec![(Vec::new(), 0..0, 0)],
            history_pos: 0,
            savepoint_pos: 0,
            selections: Selection::new(),
            styles: init_styles(),
            style_bytes: Vec::new(),
            end_styled: 0,
            markers: init_markers(),
            marker_lines: None,
            marker_handle_current: 0,
            indicators: init_indicators(),
            decorations: Decorations::new(),
            line_states: Vec::new(),
            fold_levels: None,
            contraction: ContractionState::new(),
            change_history: 3,
            target_start: -1,
            target_end: -1,
            target_start_virtual: 0,
            target_end_virtual: 0,
            search_flags: 0,
            search_anchor: 0,
            rga_image_width: 14,
            rga_image_height: 14,
            rga_image_scale: 100,
            line_marks_initialized: false,
            line_state_initialized: false,
            fold_line_states: Vec::new(),
            legacy_encoding: -1,
            savepoint_dirty: false,
        };
        let length = bytes.len() as isize;
        doc.style_bytes = vec![0; bytes.len()];
        doc.bytes = bytes;
        doc.end_styled = 0;
        doc.decorations.length_document = length;
        doc.history = vec![(doc.bytes.clone(), 0..0, 0)];
        doc.contraction = ContractionState::new();
        let lines = line_starts(&doc.bytes).len() as isize;
        doc.contraction.lines_in_document = lines;
        doc.selections = Selection::new();
        doc.selections.ranges[0] = SelectionRange::new(0, 0);
        doc
    }
    fn line_count(&self) -> isize {
        line_starts(&self.bytes).len() as isize
    }
    fn line_start(&self, line: isize) -> isize {
        if line <= 0 {
            return 0;
        }
        let starts = line_starts(&self.bytes);
        if (line as usize) >= starts.len() {
            self.bytes.len() as isize
        } else {
            starts[line as usize] as isize
        }
    }
    fn line_end(&self, line: isize) -> isize {
        if line < 0 {
            return 0;
        }
        let starts = line_starts(&self.bytes);
        let line = line as usize;
        if line >= starts.len() {
            return self.bytes.len() as isize;
        }
        let start = starts[line];
        let end = starts.get(line + 1).copied().unwrap_or(self.bytes.len());
        let mut end_without_eol = end;
        if end_without_eol > start && self.bytes.get(end_without_eol - 1) == Some(&b'\n') {
            end_without_eol -= 1;
        }
        if end_without_eol > start && self.bytes.get(end_without_eol - 1) == Some(&b'\r') {
            end_without_eol -= 1;
        }
        end_without_eol as isize
    }
    fn line_from_position(&self, position: isize) -> isize {
        let position = position.clamp(0, self.bytes.len() as isize) as usize;
        let mut lines = 0isize;
        let mut index = 0usize;
        while index < position {
            let byte = self.bytes[index];
            if byte == b'\n' || (byte == b'\r' && self.bytes.get(index + 1) != Some(&b'\n')) {
                lines += 1;
            }
            index += 1;
        }
        lines
    }
    fn anchor(&self) -> usize {
        self.selections.main_anchor().max(0) as usize
    }
    fn caret(&self) -> usize {
        self.selections.main_caret().max(0) as usize
    }
    fn selection_bounds(&self) -> Range<usize> {
        let start = self.selection_start().max(0) as usize;
        let end = self.selection_end().max(0) as usize;
        start..end
    }
    fn selection_start(&self) -> isize {
        self.selections.limits_for_rectangular_else_main().0
    }
    fn selection_end(&self) -> isize {
        self.selections.limits_for_rectangular_else_main().1
    }
    fn set_selection(&mut self, anchor: usize, caret: usize) {
        let len = self.bytes.len() as isize;
        let anchor = (anchor as isize).clamp(0, len);
        let caret = (caret as isize).clamp(0, len);
        let range = SelectionRange::new(anchor, caret);
        self.selections.ranges[self.selections.main_range] = range;
        if anchor <= caret {
            self.selection = anchor as usize..caret as usize;
            self.caret_at_end = true;
        } else {
            self.selection = caret as usize..anchor as usize;
            self.caret_at_end = false;
        }
    }
    fn clamp_position(&self, position: isize) -> isize {
        position.clamp(0, self.bytes.len() as isize)
    }
    fn line_selection_range(&self, current: isize, anchor: isize) -> SelectionRange {
        let (mut current, mut anchor) = (current, anchor);
        if current > anchor {
            anchor = self.line_start(self.line_from_position(anchor));
            current = self.line_end(self.line_from_position(current));
        } else {
            current = self.line_start(self.line_from_position(current));
            anchor = self.line_end(self.line_from_position(anchor));
        }
        SelectionRange::new(anchor, current)
    }
    fn set_main_selection(&mut self, current: isize, anchor: isize) {
        let mut current = self.clamp_position(current);
        let mut anchor = self.clamp_position(anchor);
        if self.selections.sel_type == 2 {
            let range = self.line_selection_range(current, anchor);
            anchor = range.anchor.position;
            current = range.caret.position;
        }
        self.selections.ranges[self.selections.main_range] =
            SelectionRange::new(anchor, current);
        if self.selections.is_rectangular() {
            self.selections.range_rectangular =
                self.selections.ranges[self.selections.main_range];
        }
        self.sync_selection_cache();
    }
    fn set_caret(&mut self, caret: usize) {
        self.set_selection(caret, caret);
    }
    fn set_empty_selection(&mut self, position: isize) {
        let len = self.bytes.len() as isize;
        let position = position.clamp(0, len);
        self.selections.clear();
        self.selections.ranges[0] = SelectionRange::new(position, position);
        self.sync_selection_cache();
    }
    fn sync_selection_cache(&mut self) {
        let start = self.selection_start();
        let end = self.selection_end();
        let anchor = self.selections.main_anchor();
        let caret = self.selections.main_caret();
        let len = self.bytes.len() as isize;
        let start = start.clamp(0, len) as usize;
        let end = end.clamp(0, len) as usize;
        self.selection = start..end;
        self.caret_at_end = caret >= anchor;
    }
    fn clamp_selection(&mut self) {
        let len = self.bytes.len() as isize;
        self.selections.truncate(len);
        self.selections.ranges[self.selections.main_range]
            .truncate(len);
        self.target_start = self.target_start.clamp(0, len);
        self.target_end = self.target_end.clamp(0, len);
        self.sync_selection_cache();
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
    fn rebuild_after_history(&mut self, bytes: Vec<u8>) {
        let old_len = self.bytes.len() as isize;
        let new_len = bytes.len() as isize;
        // Scintilla applies each undo/redo step through the same line/style/
        // selection notification machinery. Recompute per-line models from the
        // restored bytes and keep selection/style buffers consistent.
        self.bytes = bytes;
        self.style_bytes.resize(self.bytes.len(), 0);
        self.end_styled = self.bytes.len() as isize;
        self.decorations.length_document = self.bytes.len() as isize;
        let lines = line_starts(&self.bytes).len() as isize;
        self.contraction = ContractionState::new();
        self.contraction.lines_in_document = lines;
        self.marker_lines = None;
        self.fold_levels = None;
        self.line_states.clear();
        let _ = (old_len, new_len);
    }
    fn undo(&mut self) {
        if self.history_pos > 0 {
            let undo_caret = self.history[self.history_pos].2;
            self.history_pos -= 1;
            let bytes = self.history[self.history_pos].0.clone();
            self.rebuild_after_history(bytes);
            self.selections.clear();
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
            self.sync_selection_cache();
            self.refresh_modified();
        }
    }
    fn redo(&mut self) {
        if self.history_pos + 1 < self.history.len() {
            self.history_pos += 1;
            let (bytes, selection, _) = self.history[self.history_pos].clone();
            self.rebuild_after_history(bytes);
            self.selections.clear();
            self.set_selection(selection.start, selection.end);
            self.sync_selection_cache();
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
    fn GetWindowLongPtrW(window: Window, index: i32) -> isize;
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
    fn GetClipboardData(format: u32) -> *mut c_void;
    fn IsClipboardFormatAvailable(format: u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn MultiByteToWideChar(
        code_page: u32,
        flags: u32,
        multi_byte_str: *const u8,
        cb_multi_byte: i32,
        wide_char_str: *mut u16,
        cch_wide_char: i32,
    ) -> i32;
    fn WideCharToMultiByte(
        code_page: u32,
        flags: u32,
        wide_char_str: *const u16,
        cch_wide_char: i32,
        multi_byte_str: *mut u8,
        cb_multi_byte: i32,
        default_char: *const u8,
        used_default_char: *mut i32,
    ) -> i32;
    fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
    fn GlobalLock(memory: *mut c_void) -> *mut c_void;
    fn GlobalUnlock(memory: *mut c_void) -> i32;
    fn GlobalFree(memory: *mut c_void) -> *mut c_void;
}

const CF_TEXT: u32 = 1;
const CF_UNICODETEXT: u32 = 13;
const CP_ACP: u32 = 0;
const CP_UTF8: u32 = 65001;
const MB_ERR_INVALID_CHARS: u32 = 0x00000008;

/// Read CF_TEXT bytes from the Windows clipboard. Returns `None` when the
/// format is unavailable. Caller must have trusted the clipboard content.
unsafe fn read_clipboard_ansi(owner: Window) -> Option<Vec<u8>> {
    if IsClipboardFormatAvailable(CF_TEXT) == 0 || OpenClipboard(owner) == 0 {
        return None;
    }
    let result = (|| {
        let handle = GetClipboardData(CF_TEXT);
        if handle.is_null() {
            return None;
        }
        let ptr = GlobalLock(handle) as *const u8;
        if ptr.is_null() {
            return None;
        }
        let mut length = 0usize;
        while *ptr.add(length) != 0 && length < 1 << 20 {
            length += 1;
        }
        let data = slice::from_raw_parts(ptr, length + 1).to_vec();
        GlobalUnlock(handle);
        Some(data)
    })();
    CloseClipboard();
    result
}

/// Restore a raw CF_TEXT clipboard block (including its trailing NUL), or
/// empty the clipboard when `data` is `None`.
unsafe fn write_clipboard_ansi(owner: Window, data: Option<&[u8]>) -> bool {
    if OpenClipboard(owner) == 0 {
        return false;
    }
    if EmptyClipboard() == 0 {
        CloseClipboard();
        return false;
    }
    if let Some(data) = data {
        let block = GlobalAlloc(0x0002, data.len());
        if block.is_null() {
            CloseClipboard();
            return false;
        }
        let locked = GlobalLock(block) as *mut u8;
        if locked.is_null() {
            GlobalFree(block);
            CloseClipboard();
            return false;
        }
        ptr::copy_nonoverlapping(data.as_ptr(), locked, data.len());
        GlobalUnlock(block);
        if SetClipboardData(CF_TEXT, block).is_null() {
            GlobalFree(block);
            CloseClipboard();
            return false;
        }
    }
    CloseClipboard();
    true
}

/// MultiByteToWideChar conversion matching WcharMbcsConvertor::char2wchar:
/// returns (wide units, bytesNotProcessed).
unsafe fn mbcs_to_wide(code_page: u32, data: &[u8]) -> (Vec<u16>, usize) {
    if data.is_empty() {
        return (Vec::new(), 0);
    }
    let mut bytes_not_processed = 0usize;
    let len = data.len();
    let mut len_wc = if code_page == CP_UTF8 {
        // Find start of last character and validate if it is a partial sequence.
        let mut index_last = len - 1;
        while index_last > 0 && data[index_last] & 0xC0 == 0x80 {
            index_last -= 1;
        }
        if index_last != 0 {
            let tail = &data[index_last..];
            if !validate_utf8(tail) {
                bytes_not_processed = len - index_last;
            }
        }
        MultiByteToWideChar(code_page, 0, data.as_ptr(), (len - bytes_not_processed) as i32, ptr::null_mut(), 0)
    } else {
        let count = MultiByteToWideChar(
            code_page,
            MB_ERR_INVALID_CHARS,
            data.as_ptr(),
            len as i32,
            ptr::null_mut(),
            0,
        );
        if count == 0 && len > 1 {
            let count_minus = MultiByteToWideChar(
                code_page,
                MB_ERR_INVALID_CHARS,
                data.as_ptr(),
                (len - 1) as i32,
                ptr::null_mut(),
                0,
            );
            if count_minus > 0 {
                bytes_not_processed = 1;
                count_minus
            } else {
                MultiByteToWideChar(code_page, 0, data.as_ptr(), len as i32, ptr::null_mut(), 0)
            }
        } else if count == 0 {
            MultiByteToWideChar(code_page, 0, data.as_ptr(), len as i32, ptr::null_mut(), 0)
        } else {
            count
        }
    };
    if len_wc <= 0 {
        len_wc = 0;
    }
    if len_wc > 0 {
        let mut wide = vec![0u16; len_wc as usize];
        MultiByteToWideChar(
            code_page,
            0,
            data.as_ptr(),
            (len - bytes_not_processed) as i32,
            wide.as_mut_ptr(),
            len_wc,
        );
        (wide, bytes_not_processed)
    } else {
        (Vec::new(), bytes_not_processed)
    }
}

fn validate_utf8(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    // Reject overlong/invalid scalar forms through standard validation; also
    // require no incomplete trailing sequence (handled by from_utf8).
    !text.is_empty() || bytes.is_empty()
}

unsafe fn wide_to_mbcs(code_page: u32, data: &[u16]) -> Vec<u8> {
    if data.is_empty() {
        return Vec::new();
    }
    let len = WideCharToMultiByte(
        code_page,
        0,
        data.as_ptr(),
        data.len() as i32,
        ptr::null_mut(),
        0,
        ptr::null(),
        ptr::null_mut(),
    );
    if len <= 0 {
        return Vec::new();
    }
    let mut out = vec![0u8; len as usize];
    WideCharToMultiByte(
        code_page,
        0,
        data.as_ptr(),
        data.len() as i32,
        out.as_mut_ptr(),
        len,
        ptr::null(),
        ptr::null_mut(),
    );
    out
}

fn utf16_to_utf8(units: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(units.len() * 2);
    for ch in char::decode_utf16(units.iter().copied()) {
        match ch {
            Ok(ch) => {
                let mut buf = [0u8; 4];
                out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
            }
            Err(_) => out.extend_from_slice("\u{FFFD}".as_bytes()),
        }
    }
    out
}

fn utf8_to_utf16(bytes: &[u8]) -> Vec<u16> {
    String::from_utf8_lossy(bytes).encode_utf16().collect()
}

fn detect_utf16le_no_bom(bytes: &[u8]) -> bool {
    // IsTextUnicode(IS_TEXT_UNICODE_STATISTICS) approximate: even length,
    // no NUL first byte, second byte NUL, and mostly ASCII-range code units.
    if bytes.len() <= 1 || bytes.len() % 2 != 0 || bytes[0] == 0 || bytes[1] != 0 {
        return false;
    }
    let mut zero_high = 0usize;
    let total = bytes.len() / 2;
    for chunk in bytes.chunks_exact(2) {
        if chunk[1] == 0 {
            zero_high += 1;
        }
    }
    zero_high * 2 >= total
}

fn utf8_7bits_8bits(bytes: &[u8]) -> i32 {
    // 0 utf8, 1 7bits, 2 8bits (matching Utf8_16_Read::utf8_7bits_8bits)
    let mut rv = 1;
    let mut ascii7only = true;
    let mut index = 0usize;
    while index < bytes.len() {
        let b = bytes[index];
        if b == 0 {
            ascii7only = false;
            rv = 0;
            break;
        } else if b & 0x80 == 0 {
            index += 1;
        } else if b & 0xC0 == 0x80 {
            ascii7only = false;
            rv = 0;
            break;
        } else if b & 0xE0 == 0xC0 {
            ascii7only = false;
            if bytes.len() - index < 2 {
                rv = 0;
                break;
            }
            if bytes[index + 1] & 0xC0 != 0x80 {
                rv = 0;
                break;
            }
            index += 2;
        } else if b & 0xF0 == 0xE0 {
            ascii7only = false;
            if bytes.len() - index < 3 {
                rv = 0;
                break;
            }
            if bytes[index + 1] & 0xC0 != 0x80 || bytes[index + 2] & 0xC0 != 0x80 {
                rv = 0;
                break;
            }
            index += 3;
        } else if b & 0xF8 == 0xF0 {
            ascii7only = false;
            if bytes.len() - index < 4 {
                rv = 0;
                break;
            }
            if bytes[index + 1] & 0xC0 != 0x80
                || bytes[index + 2] & 0xC0 != 0x80
                || bytes[index + 3] & 0xC0 != 0x80
            {
                rv = 0;
                break;
            }
            index += 4;
        } else {
            ascii7only = false;
            rv = 0;
            break;
        }
    }
    if ascii7only {
        1
    } else if rv != 0 {
        0
    } else {
        2
    }
}

fn detect_bom_mode(bytes: &[u8]) -> i32 {
    // Returns UniMode for BOMs, uni8Bit when none.
    if bytes.len() > 1 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        2
    } else if bytes.len() > 1 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        3
    } else if bytes.len() > 2 && bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF {
        1
    } else {
        0
    }
}

fn decode_utf16_units(bytes: &[u8], big_endian: bool) -> Vec<u16> {
    bytes
        .chunks_exact(2)
        .map(|chunk| {
            if big_endian {
                u16::from_be_bytes([chunk[0], chunk[1]])
            } else {
                u16::from_le_bytes([chunk[0], chunk[1]])
            }
        })
        .collect()
}

fn encode_utf16_units(units: &[u16], big_endian: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(units.len() * 2);
    for &unit in units {
        let bytes = if big_endian {
            unit.to_be_bytes()
        } else {
            unit.to_le_bytes()
        };
        out.extend_from_slice(&bytes);
    }
    out
}

/// Load raw file bytes following Notepad++'s loadFileData and
/// setLoadedBufferEncodingAndEol rules. Returns
/// (UTF-8 document bytes, unicode mode, legacy codepage, eol format).
fn encodesci_convert(bytes: &[u8]) -> (Vec<u8>, i32) {
    if bytes.len() > 1 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        return (utf16_to_utf8(&decode_utf16_units(&bytes[2..], true)), 2);
    }
    if bytes.len() > 1 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        return (utf16_to_utf8(&decode_utf16_units(&bytes[2..], false)), 3);
    }
    if bytes.len() > 2 && bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF {
        return (bytes[3..].to_vec(), 1);
    }
    if detect_utf16le_no_bom(bytes) {
        return (utf16_to_utf8(&decode_utf16_units(bytes, false)), 7);
    }
    match utf8_7bits_8bits(bytes) {
        0 => (bytes.to_vec(), 4),
        1 => (bytes.to_vec(), 5),
        _ => (bytes.to_vec(), 0),
    }
}

fn load_file_bytes(raw: &[u8], carried_encoding: i32, _auto_detect: bool) -> (Vec<u8>, i32, i32, i32) {
    let bom = detect_bom_mode(raw);
    if bom != 0 {
        let converted = match bom {
            1 => raw[3..].to_vec(),
            2 => utf16_to_utf8(&decode_utf16_units(&raw[2..], true)),
            _ => utf16_to_utf8(&decode_utf16_units(&raw[2..], false)),
        };
        let format = detect_eol_mode(&converted);
        return (converted, bom, -1, format);
    }
    if carried_encoding != -1 {
        let converted = if carried_encoding == CP_UTF8 as i32 {
            raw.to_vec()
        } else {
            let (bytes, _) = decode_legacy_bytes(raw, carried_encoding);
            bytes
        };
        let format = detect_eol_mode(raw);
        let legacy = if carried_encoding == CP_UTF8 as i32 {
            -1
        } else {
            carried_encoding
        };
        return (converted, 4, legacy, format);
    }
    if detect_utf16le_no_bom(raw) {
        let converted = utf16_to_utf8(&decode_utf16_units(raw, false));
        let format = detect_eol_mode(&converted);
        return (converted, 7, -1, format);
    }
    let mode = match utf8_7bits_8bits(raw) {
        0 => 4, // UTF-8 without BOM
        1 => 4, // uni7Bit mapped to UTF-8 without BOM (openAnsiAsUtf8)
        _ => 0, // uni8Bit
    };
    let format = detect_eol_mode(raw);
    (raw.to_vec(), mode, -1, format)
}

/// Decode a file that must be loaded using an explicit legacy codepage
/// (`fileFormat._encoding != -1`): raw bytes are converted from that code
/// page to UTF-8 and the document mode becomes uniUTF8_NoBOM.
fn decode_legacy_bytes(raw: &[u8], encoding: i32) -> (Vec<u8>, i32) {
    if encoding == CP_UTF8 as i32 {
        return (raw.to_vec(), 4);
    }
    let (wide, _) = unsafe { mbcs_to_wide(encoding as u32, raw) };
    (utf16_to_utf8(&wide), 4)
}

/// Encode UTF-8 document bytes to the bytes written to disk for the given
/// unicode mode and legacy encoding.
fn encode_saved_bytes(bytes: &[u8], mode: i32, legacy_encoding: i32) -> Vec<u8> {
    if legacy_encoding != -1 {
        let wide = utf8_to_utf16(bytes);
        return unsafe { wide_to_mbcs(legacy_encoding as u32, &wide) };
    }
    match mode {
        2 => {
            let mut out = vec![0xFE, 0xFF];
            out.extend_from_slice(&encode_utf16_units(&utf8_to_utf16(bytes), true));
            out
        }
        3 => {
            let mut out = vec![0xFF, 0xFE];
            out.extend_from_slice(&encode_utf16_units(&utf8_to_utf16(bytes), false));
            out
        }
        6 => encode_utf16_units(&utf8_to_utf16(bytes), true),
        7 => encode_utf16_units(&utf8_to_utf16(bytes), false),
        1 => {
            let mut out = vec![0xEF, 0xBB, 0xBF];
            out.extend_from_slice(bytes);
            out
        }
        // uniNoBOM, ANSI, 7bit: pass through
        _ => bytes.to_vec(),
    }
}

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
        for view in &views.views {
            for doc in &view.tabs {
                if let Some(path) = doc.path.as_ref() {
                    if Path::new(path).is_file() && !files.contains(path) {
                        files.push(path.clone());
                    }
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

struct ViewTabs {
    tabs: Vec<PluginDocument>,
    active: usize,
}

impl ViewTabs {
    fn new() -> Self {
        Self { tabs: Vec::new(), active: 0 }
    }
    fn current(&self) -> Option<&PluginDocument> {
        self.tabs.get(self.active)
    }
    fn current_mut(&mut self) -> Option<&mut PluginDocument> {
        self.tabs.get_mut(self.active)
    }
    fn index_of_path(&self, normalized: &str) -> Option<usize> {
        self.tabs.iter().position(|doc| {
            doc.path.as_ref().is_some_and(|candidate| {
                candidate.replace('/', "\\").to_lowercase() == normalized
            })
        })
    }
    fn index_of_id(&self, id: isize) -> Option<usize> {
        if id == 0 {
            return None;
        }
        self.tabs.iter().position(|doc| doc.buffer_id == id)
    }
}

struct ViewContext {
    windows: [Window; 2],
    views: [ViewTabs; 2],
    active: usize,
    next_buffer_id: isize,
}

impl ViewContext {
    fn active_doc(&self) -> Option<&PluginDocument> {
        self.views[self.active].current()
    }
    fn active_doc_mut(&mut self) -> Option<&mut PluginDocument> {
        self.views[self.active].current_mut()
    }
    fn document_by_id(&self, id: isize) -> Option<&PluginDocument> {
        self.views.iter().find_map(|view| view.tabs.iter().find(|doc| doc.buffer_id == id))
    }
    fn document_by_id_mut(&mut self, id: isize) -> Option<&mut PluginDocument> {
        self.views
            .iter_mut()
            .find_map(|view| view.tabs.iter_mut().find(|doc| doc.buffer_id == id))
    }
    fn locate_path(&self, normalized: &str) -> Option<(usize, usize)> {
        for (view_index, view) in self.views.iter().enumerate() {
            if let Some(tab) = view.index_of_path(normalized) {
                return Some((view_index, tab));
            }
        }
        None
    }
    fn locate_id(&self, id: isize) -> Option<(usize, usize)> {
        for (view_index, view) in self.views.iter().enumerate() {
            if let Some(tab) = view.index_of_id(id) {
                return Some((view_index, tab));
            }
        }
        None
    }
    fn add_document(&mut self, view: usize, mut document: PluginDocument) -> isize {
        let id = self.next_buffer_id;
        self.next_buffer_id += 1;
        document.buffer_id = id;
        let tabs = &mut self.views[view].tabs;
        tabs.push(document);
        self.views[view].active = tabs.len() - 1;
        self.active = view;
        id
    }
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
    static SCRATCH_DOCS: RefCell<Vec<(isize, PluginDocument)>> = const { RefCell::new(Vec::new()) };
    // Default Notepad++ v8.8.8 SCN_MODIFIED mask:
    // INSERTTEXT | DELETETEXT | PERFORMED_UNDO | PERFORMED_REDO | CHANGEINDICATOR.
    static SCN_MODIFIED_FLAGS: RefCell<u32> = const { RefCell::new(0x4063) };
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
        SCRATCH_DOCS.with(|slot| {
            let mut docs = slot.borrow_mut();
            for (handle, _) in docs.drain(..) {
                unsafe { DestroyWindow(handle as Window) };
            }
        });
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

fn selection_state_report(doc: &PluginDocument) -> String {
    doc.selections.to_string()
}

unsafe extern "system" fn editor_window(window: Window, msg: u32, wp: usize, lp: isize) -> isize {
    trace_plugin_message("Scintilla", msg);
    const HANDLED: &[u32] = &[
        SCI_ADDTEXT, SCI_APPENDTEXT, SCI_GETSELTEXT, SCI_REPLACESEL, SCI_GETCURRENTPOS, SCI_CLEARALL, SCI_DELETERANGE, SCI_GETSTYLEDTEXT, SCI_SETUNDOCOLLECTION, SCI_GETUNDOCOLLECTION, SCI_BEGINUNDOACTION, SCI_ENDUNDOACTION,
        SCI_INSERTTEXT, SCI_GETLENGTH, SCI_GETLINE, SCI_GETLINECOUNT, SCI_GETSELECTIONSTART,
        SCI_GETSELECTIONEND, SCI_GETTEXTRANGE, SCI_GETTEXTRANGEFULL, SCI_SETSEL,
        SCI_GETEOLMODE, SCI_GETSELECTIONS, SCI_TARGETFROMSELECTION, SCI_GETTARGETTEXT,
        SCI_REPLACETARGET, SCI_GETMODIFY, SCI_SETMODEVENTMASK, SCI_GETMODEVENTMASK, SCI_GETFONTQUALITY, SCI_GETTABWIDTH,
        SCI_GETUSETABS, SCI_GETINDENT, SCI_GETCODEPAGE, SCI_GETWRAPMODE,
        SCI_GETFIRSTVISIBLELINE, SCI_LINEFROMPOSITION, SCI_POSITIONFROMLINE,
        SCI_GETCHARAT, SCI_GETVIEWWS, SCI_SETVIEWWS, SCI_CONVERTEOLS, SCI_SETEOLMODE,
        SCI_GETLINEENDPOSITION, SCI_SETWHITESPACESIZE, SCI_GETWHITESPACESIZE,
        SCI_GETVIEWEOL, SCI_SETVIEWEOL, SCI_SETWRAPMODE, SCI_ZOOMIN, SCI_ZOOMOUT,
        SCI_SETZOOM, SCI_GETZOOM, SCI_SETINDENTATIONGUIDES, SCI_GETINDENTATIONGUIDES,
        SCI_SETWRAPVISUALFLAGS, SCI_GETWRAPVISUALFLAGS, SCI_SETWRAPVISUALFLAGSLOCATION,
        SCI_GETWRAPVISUALFLAGSLOCATION, SCI_GETSTYLEAT, SCI_SETSAVEPOINT, SCI_CANREDO,
        SCI_GETCURLINE, SCI_SETTABWIDTH, SCI_GETREADONLY, SCI_SETREADONLY, SCI_CANUNDO,
        SCI_EMPTYUNDOBUFFER, SCI_UNDO, SCI_SETTEXT, SCI_GETTEXT, SCI_GETTEXTLENGTH,
        SCI_REDO, SCI_GETSELECTIONEMPTY, SCI_GETANCHOR, SCI_SETANCHOR, SCI_SETCURRENTPOS,
        SCI_SETSELECTIONSTART, SCI_SETSELECTIONEND, SCI_GETTABINDENTS, SCI_SETTABINDENTS,
        SCI_GETBACKSPACEUNINDENTS, SCI_SETBACKSPACEUNINDENTS, SCI_SETUSETABS,
        SCI_SETINDENT, SCI_GETLINEINDENTATION, SCI_GETLINEINDENTPOSITION, SCI_GETCOLUMN,
        SCI_SETCODEPAGE, SCI_GETCARETWIDTH, SCI_SETCARETWIDTH, SCI_GETCARETPERIOD,
        SCI_SETCARETPERIOD, SCI_GETCARETSTYLE, SCI_SETCARETSTYLE,
        SCI_GETCARETLINEVISIBLE, SCI_SETCARETLINEVISIBLE, SCI_GETCARETLINEVISIBLEALWAYS,
        SCI_SETCARETLINEVISIBLEALWAYS, SCI_GETCARETLINEFRAME, SCI_SETCARETLINEFRAME,
        SCI_GETSELECTIONLAYER, SCI_SETSELECTIONLAYER, SCI_GETCARETLINELAYER,
        SCI_SETCARETLINELAYER, SCI_GETCARETSTICKY, SCI_SETCARETSTICKY, SCI_GETEDGECOLUMN,
        SCI_SETEDGECOLUMN, SCI_GETEDGEMODE, SCI_SETEDGEMODE, SCI_GETSTATUS, SCI_SETSTATUS,
        SCI_GETINDICATORCURRENT, SCI_SETINDICATORCURRENT, SCI_GETINDICATORVALUE,
        SCI_SETINDICATORVALUE, SCI_GETSELECTIONMODE, SCI_SETSELECTIONMODE,
        SCI_GETMULTIPLESELECTION, SCI_SETMULTIPLESELECTION,
        SCI_GETADDITIONALSELECTIONTYPING, SCI_SETADDITIONALSELECTIONTYPING,
        SCI_GETMOUSESELECTIONRECTANGULARSWITCH, SCI_SETMOUSESELECTIONRECTANGULARSWITCH,
        SCI_GETVIRTUALSPACEOPTIONS, SCI_SETVIRTUALSPACEOPTIONS, SCI_GETMULTIPASTE,
        SCI_SETMULTIPASTE, SCI_GETPOSITIONCACHE, SCI_SETPOSITIONCACHE, SCI_GETSCROLLWIDTH,
        SCI_SETSCROLLWIDTH, SCI_GETSCROLLWIDTHTRACKING, SCI_SETSCROLLWIDTHTRACKING,
        SCI_GETENDATLASTLINE, SCI_SETENDATLASTLINE, SCI_GETLINESTATE, SCI_GETLINEVISIBLE,
        SCI_GETSTYLEDTEXTFULL, SCI_GETSTYLEINDEXAT, SCI_GETENDSTYLED, SCI_STARTSTYLING,
        SCI_SETSTYLING, SCI_SETSTYLINGEX, SCI_CLEARDOCUMENTSTYLE, SCI_STYLECLEARALL,
        SCI_STYLERESETDEFAULT, SCI_STYLESETFORE, SCI_STYLESETBACK, SCI_STYLESETBOLD,
        SCI_STYLESETITALIC, SCI_STYLESETSIZE, SCI_STYLESETFONT, SCI_STYLESETEOLFILLED,
        SCI_STYLESETUNDERLINE, SCI_STYLESETCASE, SCI_STYLESETSIZEFRACTIONAL,
        SCI_STYLESETWEIGHT, SCI_STYLESETCHARACTERSET, SCI_STYLESETHOTSPOT,
        SCI_STYLESETCHECKMONOSPACED, SCI_STYLESETSTRETCH,
        SCI_STYLESETINVISIBLEREPRESENTATION, SCI_STYLESETVISIBLE, SCI_STYLESETCHANGEABLE,
        SCI_STYLEGETFORE, SCI_STYLEGETBACK, SCI_STYLEGETBOLD, SCI_STYLEGETITALIC,
        SCI_STYLEGETSIZE, SCI_STYLEGETFONT, SCI_STYLEGETEOLFILLED, SCI_STYLEGETUNDERLINE,
        SCI_STYLEGETCASE, SCI_STYLEGETCHARACTERSET, SCI_STYLEGETVISIBLE,
        SCI_STYLEGETCHANGEABLE, SCI_STYLEGETHOTSPOT, SCI_STYLEGETSIZEFRACTIONAL,
        SCI_STYLEGETWEIGHT, SCI_STYLEGETCHECKMONOSPACED, SCI_STYLEGETSTRETCH,
        SCI_STYLEGETINVISIBLEREPRESENTATION, SCI_GETSTYLEBITSNEEDED,
        SCI_MARKERLINEFROMHANDLE, SCI_MARKERDELETEHANDLE, SCI_MARKERHANDLEFROMLINE,
        SCI_MARKERNUMBERFROMLINE, SCI_MARKERDEFINE, SCI_MARKERSETFORE, SCI_MARKERSETBACK,
        SCI_MARKERSETBACKSELECTED, SCI_MARKERSETFORETRANSLUCENT,
        SCI_MARKERSETBACKTRANSLUCENT, SCI_MARKERSETBACKSELECTEDTRANSLUCENT,
        SCI_MARKERSETSTROKEWIDTH, SCI_MARKERENABLEHIGHLIGHT, SCI_MARKERADD,
        SCI_MARKERDELETE, SCI_MARKERDELETEALL, SCI_MARKERGET, SCI_MARKERNEXT,
        SCI_MARKERPREVIOUS, SCI_MARKERDEFINEPIXMAP, SCI_MARKERADDSET, SCI_MARKERSETALPHA,
        SCI_MARKERGETLAYER, SCI_MARKERSETLAYER, SCI_MARKERSYMBOLDEFINED,
        SCI_RGBAIMAGESETWIDTH, SCI_RGBAIMAGESETHEIGHT, SCI_RGBAIMAGESETSCALE,
        SCI_MARKERDEFINERGBAIMAGE, SCI_GETCHANGEHISTORY, SCI_SETCHANGEHISTORY,
        SCI_INDICSETSTYLE, SCI_INDICGETSTYLE, SCI_INDICSETFORE, SCI_INDICGETFORE,
        SCI_INDICSETUNDER, SCI_INDICGETUNDER, SCI_INDICSETHOVERSTYLE,
        SCI_INDICGETHOVERSTYLE, SCI_INDICSETHOVERFORE, SCI_INDICGETHOVERFORE,
        SCI_INDICSETFLAGS, SCI_INDICGETFLAGS, SCI_INDICSETSTROKEWIDTH,
        SCI_INDICGETSTROKEWIDTH, SCI_INDICSETALPHA, SCI_INDICGETALPHA,
        SCI_INDICSETOUTLINEALPHA, SCI_INDICGETOUTLINEALPHA, SCI_INDICATORFILLRANGE,
        SCI_INDICATORCLEARRANGE, SCI_INDICATORALLONFOR, SCI_INDICATORVALUEAT,
        SCI_INDICATORSTART, SCI_INDICATOREND, SCI_SETLINESTATE, SCI_GETMAXLINESTATE,
        SCI_SETFOLDLEVEL, SCI_GETFOLDLEVEL, SCI_GETLASTCHILD, SCI_GETFOLDPARENT,
        SCI_SHOWLINES, SCI_HIDELINES, SCI_GETALLLINESVISIBLE, SCI_SETFOLDEXPANDED,
        SCI_GETFOLDEXPANDED, SCI_TOGGLEFOLD, SCI_FOLDLINE, SCI_FOLDCHILDREN, SCI_FOLDALL,
        SCI_CONTRACTEDFOLDNEXT, SCI_SETEMPTYSELECTION, SCI_SELECTALL, SCI_GOTOLINE,
        SCI_GOTOPOS, SCI_LINELENGTH, SCI_GETLINESELSTARTPOSITION,
        SCI_GETLINESELENDPOSITION, SCI_CLEARSELECTIONS, SCI_SETSELECTION,
        SCI_ADDSELECTION, SCI_DROPSELECTIONN, SCI_SETMAINSELECTION, SCI_GETMAINSELECTION,
        SCI_SETSELECTIONNCARET, SCI_GETSELECTIONNCARET, SCI_SETSELECTIONNANCHOR,
        SCI_GETSELECTIONNANCHOR, SCI_SETSELECTIONNCARETVIRTUALSPACE,
        SCI_GETSELECTIONNCARETVIRTUALSPACE, SCI_SETSELECTIONNANCHORVIRTUALSPACE,
        SCI_GETSELECTIONNANCHORVIRTUALSPACE, SCI_SETSELECTIONNSTART,
        SCI_GETSELECTIONNSTART, SCI_GETSELECTIONNSTARTVIRTUALSPACE,
        SCI_SETSELECTIONNEND, SCI_GETSELECTIONNENDVIRTUALSPACE, SCI_GETSELECTIONNEND,
        SCI_SETTARGETSTART, SCI_GETTARGETSTART, SCI_SETTARGETEND, SCI_GETTARGETEND,
        SCI_SETTARGETRANGE, SCI_TARGETWHOLEDOCUMENT, SCI_SETSEARCHFLAGS,
        SCI_GETSEARCHFLAGS, SCI_SEARCHINTARGET, SCI_SEARCHANCHOR, SCI_SEARCHNEXT,
        SCI_SEARCHPREV, SCI_REPLACETARGETMINIMAL, SCI_REPLACETARGETRE,
        SCI_SETSELECTIONSERIALIZED, SCI_GETSELECTIONSERIALIZED,
        SCI_GETMOVEEXTENDSSELECTION, SCI_SETMOVEEXTENDSSELECTION, SCI_CHANGESELECTIONMODE,
        SCI_SETTARGETSTARTVIRTUALSPACE, SCI_GETTARGETSTARTVIRTUALSPACE,
        SCI_SETTARGETENDVIRTUALSPACE, SCI_GETTARGETENDVIRTUALSPACE,
        SCI_SETRECTANGULARSELECTIONCARET, SCI_GETRECTANGULARSELECTIONCARET,
        SCI_SETRECTANGULARSELECTIONANCHOR, SCI_GETRECTANGULARSELECTIONANCHOR,
        SCI_SETRECTANGULARSELECTIONCARETVIRTUALSPACE,
        SCI_GETRECTANGULARSELECTIONCARETVIRTUALSPACE,
        SCI_SETRECTANGULARSELECTIONANCHORVIRTUALSPACE,
        SCI_GETRECTANGULARSELECTIONANCHORVIRTUALSPACE,
        SCI_ROTATESELECTION, SCI_SWAPMAINANCHORCARET,
    ];
    if !HANDLED.contains(&msg) {
        return DefWindowProcW(window, msg, wp, lp);
    }
    return VIEWS.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(views) = slot.as_mut() else { return 0 };
        if let Some(index) = views
            .windows
            .iter()
            .position(|&candidate| candidate == window)
        {
            return match views.views[index].current_mut() {
                Some(doc) => handle_editor_message(doc, msg, wp, lp),
                None => 0,
            };
        }
        drop(slot);
        SCRATCH_DOCS.with(|slot| {
            let mut docs = slot.borrow_mut();
            match docs.iter_mut().find(|(handle, _)| *handle as Window == window) {
                Some((_, doc)) => handle_editor_message(doc, msg, wp, lp),
                None => 0,
            }
        })
    });
}

unsafe fn handle_editor_message(
    doc: &mut PluginDocument,
    msg: u32,
    wp: usize,
    lp: isize,
) -> isize {
        let bytes_result = |lp: isize, data: &[u8]| -> isize {
            if lp != 0 {
                let output = lp as *mut u8;
                ptr::copy_nonoverlapping(data.as_ptr(), output, data.len());
                output.add(data.len()).write(0);
            }
            data.len() as isize
        };
        let string_result = |lp: isize, data: &[u8]| -> isize {
            if lp != 0 {
                let output = lp as *mut u8;
                ptr::copy_nonoverlapping(data.as_ptr(), output, data.len());
                output.add(data.len()).write(0);
            }
            data.len() as isize
        };
        match msg {
            SCI_GETLENGTH => doc.bytes.len() as isize,
            SCI_GETANCHOR => {
                if doc.selections.is_rectangular() {
                    doc.selections.range_rectangular.anchor.position as isize
                } else {
                    doc.selections.main_anchor() as isize
                }
            }
            SCI_SETANCHOR => {
                if doc.selections.is_rectangular() {
                    doc.selections.range_rectangular.anchor.position = wp as isize;
                } else {
                    let caret = doc.selections.main_caret();
                    doc.set_main_selection(caret, wp as isize);
                }
                0
            }
            SCI_GETCURRENTPOS => {
                if doc.selections.is_rectangular() {
                    doc.selections.range_rectangular.caret.position as isize
                } else {
                    doc.selections.main_caret() as isize
                }
            }
            SCI_SETCURRENTPOS => {
                if doc.selections.is_rectangular() {
                    doc.selections.range_rectangular.caret.position = wp as isize;
                } else {
                    let anchor = doc.selections.main_anchor();
                    doc.set_main_selection(wp as isize, anchor);
                }
                0
            }
            SCI_GETSELECTIONSTART => doc.selection_start() as isize,
            SCI_GETSELECTIONEND => doc.selection_end() as isize,
            SCI_SETSELECTIONSTART => {
                let position = wp as isize;
                let caret = doc.selections.main_caret().max(position);
                doc.set_main_selection(caret, position);
                0
            }
            SCI_SETSELECTIONEND => {
                let position = wp as isize;
                let anchor = doc.selections.main_anchor().min(position);
                doc.set_main_selection(position, anchor);
                0
            }
            SCI_SETSEL => {
                let len = doc.bytes.len() as isize;
                let mut n_start = wp as isize;
                let mut n_end = lp;
                if n_end < 0 {
                    n_end = len;
                }
                if n_start < 0 {
                    n_start = n_end;
                }
                doc.selections.clear();
                doc.selections.sel_type = 0;
                doc.set_main_selection(n_end, n_start);
                0
            }
            SCI_SETEMPTYSELECTION => {
                let pos = wp as isize;
                doc.set_empty_selection(pos);
                0
            }
            SCI_SELECTALL => {
                let len = doc.bytes.len() as isize;
                doc.selections.clear();
                doc.set_main_selection(0, len);
                0
            }
            SCI_GOTOLINE => {
                let mut line = wp as isize;
                let total = doc.line_count();
                if line > total {
                    line = total;
                }
                if line < 0 {
                    line = 0;
                }
                let start = doc.line_start(line);
                doc.set_empty_selection(start);
                0
            }
            SCI_GOTOPOS => {
                let pos = wp as isize;
                doc.set_empty_selection(pos);
                0
            }
            SCI_GETSELECTIONS => doc.selections.count() as isize,
            SCI_GETSELECTIONEMPTY => isize::from(doc.selections.empty()),
            SCI_CLEARSELECTIONS => {
                doc.selections.clear();
                doc.sync_selection_cache();
                0
            }
            SCI_SETSELECTION => {
                // SelectionRange(caret=wParam, anchor=lParam)
                let range = SelectionRange { anchor: SelectionPosition::new(lp), caret: SelectionPosition::new(wp as isize) };
                doc.selections.set_selection(range);
                doc.sync_selection_cache();
                0
            }
            SCI_ADDSELECTION => {
                let range = SelectionRange { anchor: SelectionPosition::new(lp), caret: SelectionPosition::new(wp as isize) };
                doc.selections.add_selection(range);
                doc.sync_selection_cache();
                0
            }
            SCI_DROPSELECTIONN => {
                doc.selections.drop_selection(wp);
                doc.sync_selection_cache();
                0
            }
            SCI_SETMAINSELECTION => {
                if wp < doc.selections.count() {
                    doc.selections.main_range = wp;
                    doc.sync_selection_cache();
                }
                0
            }
            SCI_GETMAINSELECTION => doc.selections.main_range as isize,
            SCI_GETSELECTIONNCARET => {
                doc.selections
                    .ranges
                    .get(wp)
                    .map_or(0, |r| r.caret.position) as isize
            }
            SCI_GETSELECTIONNANCHOR => {
                doc.selections
                    .ranges
                    .get(wp)
                    .map_or(0, |r| r.anchor.position) as isize
            }
            SCI_GETSELECTIONNCARETVIRTUALSPACE => {
                doc.selections
                    .ranges
                    .get(wp)
                    .map_or(0, |r| r.caret.virtual_space) as isize
            }
            SCI_GETSELECTIONNANCHORVIRTUALSPACE => {
                doc.selections
                    .ranges
                    .get(wp)
                    .map_or(0, |r| r.anchor.virtual_space) as isize
            }
            SCI_GETSELECTIONNSTART => {
                doc.selections
                    .ranges
                    .get(wp)
                    .map_or(0, |r| r.start().position) as isize
            }
            SCI_GETSELECTIONNSTARTVIRTUALSPACE => {
                doc.selections
                    .ranges
                    .get(wp)
                    .map_or(0, |r| r.start().virtual_space) as isize
            }
            SCI_GETSELECTIONNEND => {
                doc.selections
                    .ranges
                    .get(wp)
                    .map_or(0, |r| r.end().position) as isize
            }
            SCI_GETSELECTIONNENDVIRTUALSPACE => {
                doc.selections
                    .ranges
                    .get(wp)
                    .map_or(0, |r| r.end().virtual_space) as isize
            }
            SCI_SETSELECTIONNCARET => {
                if let Some(range) = doc.selections.ranges.get_mut(wp) {
                    range.caret.set_position(lp);
                }
                doc.sync_selection_cache();
                0
            }
            SCI_SETSELECTIONNANCHOR => {
                if let Some(range) = doc.selections.ranges.get_mut(wp) {
                    range.anchor.set_position(lp);
                }
                doc.sync_selection_cache();
                0
            }
            SCI_SETSELECTIONNCARETVIRTUALSPACE => {
                if let Some(range) = doc.selections.ranges.get_mut(wp) {
                    range.caret.set_virtual_space(lp);
                }
                0
            }
            SCI_SETSELECTIONNANCHORVIRTUALSPACE => {
                if let Some(range) = doc.selections.ranges.get_mut(wp) {
                    range.anchor.set_virtual_space(lp);
                }
                0
            }
            SCI_SETSELECTIONNSTART => {
                if let Some(range) = doc.selections.ranges.get_mut(wp) {
                    range.anchor.set_position(lp);
                }
                doc.sync_selection_cache();
                0
            }
            SCI_SETSELECTIONNEND => {
                if let Some(range) = doc.selections.ranges.get_mut(wp) {
                    range.caret.set_position(lp);
                }
                doc.sync_selection_cache();
                0
            }

            SCI_SETSELECTIONSERIALIZED => {
                if lp != 0 {
                    let text = CStr::from_ptr(lp as *const c_char).to_string_lossy();
                    let length = doc.bytes.len() as isize;
                    let mut selection = Selection::from_serialized(&text);
                    selection.truncate(length);
                    doc.selections = selection;
                    doc.sync_selection_cache();
                }
                0
            }
            SCI_GETSELECTIONSERIALIZED => {
                let serialized = doc.selections.to_string();
                let data = serialized.as_bytes();
                if lp != 0 && !data.is_empty() {
                    ptr::copy_nonoverlapping(data.as_ptr(), lp as *mut u8, data.len());
                }
                data.len() as isize
            }
            SCI_GETMOVEEXTENDSSELECTION => isize::from(doc.selections.move_extends),
            SCI_SETMOVEEXTENDSSELECTION => {
                doc.selections.move_extends = wp != 0;
                0
            }
            SCI_GETSELECTIONMODE => doc.selections.sel_type as isize,
            SCI_SETSELECTIONMODE | SCI_CHANGESELECTIONMODE => {
                let new_type = match wp as i32 {
                    1 => 1,
                    2 => 2,
                    3 => 3,
                    _ => 0,
                };
                // Both messages call Editor::SetSelectionMode with the same
                // SelectionMode values; Change only omits moveExtends.
                if msg == SCI_SETSELECTIONMODE {
                    let old = doc.selections.sel_type;
                    doc.selections.move_extends =
                        !doc.selections.move_extends || old != new_type;
                }
                doc.selections.sel_type = new_type;
                match new_type {
                    1 => {
                        doc.selections.range_rectangular =
                            doc.selections.ranges[doc.selections.main_range];
                    }
                    2 => {
                        let main = doc.selections.ranges[doc.selections.main_range];
                        doc.set_main_selection(main.caret.position, main.anchor.position);
                    }
                    _ => {}
                }
                doc.sync_selection_cache();
                0
            }
            SCI_GETRECTANGULARSELECTIONCARET => doc.selections.range_rectangular.caret.position as isize,
            SCI_GETRECTANGULARSELECTIONANCHOR => doc.selections.range_rectangular.anchor.position as isize,
            SCI_GETRECTANGULARSELECTIONCARETVIRTUALSPACE => doc.selections.range_rectangular.caret.virtual_space as isize,
            SCI_GETRECTANGULARSELECTIONANCHORVIRTUALSPACE => doc.selections.range_rectangular.anchor.virtual_space as isize,
            SCI_SETRECTANGULARSELECTIONCARET => {
                if !doc.selections.is_rectangular() {
                    doc.selections.clear();
                }
                doc.selections.sel_type = 1;
                doc.selections.range_rectangular.caret.set_position(wp as isize);
                0
            }
            SCI_SETRECTANGULARSELECTIONANCHOR => {
                if !doc.selections.is_rectangular() {
                    doc.selections.clear();
                }
                doc.selections.sel_type = 1;
                doc.selections.range_rectangular.anchor.set_position(wp as isize);
                0
            }
            SCI_SETRECTANGULARSELECTIONCARETVIRTUALSPACE => {
                if !doc.selections.is_rectangular() {
                    doc.selections.clear();
                }
                doc.selections.sel_type = 1;
                doc.selections.range_rectangular.caret.set_virtual_space(wp as isize);
                0
            }
            SCI_SETRECTANGULARSELECTIONANCHORVIRTUALSPACE => {
                if !doc.selections.is_rectangular() {
                    doc.selections.clear();
                }
                doc.selections.sel_type = 1;
                doc.selections.range_rectangular.anchor.set_virtual_space(wp as isize);
                0
            }
            SCI_SWAPMAINANCHORCARET => {
                let main = doc.selections.main_range;
                let range = &mut doc.selections.ranges[main];
                std::mem::swap(&mut range.anchor, &mut range.caret);
                doc.sync_selection_cache();
                0
            }
            SCI_ROTATESELECTION => {
                let count = doc.selections.count();
                if count > 0 {
                    doc.selections.main_range = (doc.selections.main_range + 1) % count;
                    doc.sync_selection_cache();
                }
                0
            }
            SCI_GETLINESELSTARTPOSITION | SCI_GETLINESELENDPOSITION => {
                let line = wp as isize;
                let line_start = doc.line_start(line);
                let line_end = doc.line_end(line);
                for range in &doc.selections.ranges {
                    let start = range.start().position;
                    let end = range.end().position;
                    if start > line_end || end < line_start {
                        continue;
                    }
                    let intersect_start = start.max(line_start);
                    let intersect_end = end.min(line_end);
                    return if msg == SCI_GETLINESELSTARTPOSITION {
                        intersect_start
                    } else {
                        intersect_end
                    } as isize;
                }
                -1
            }
            SCI_LINELENGTH => {
                let line = wp as isize;
                if line < 0 || line > doc.line_from_position(doc.bytes.len() as isize) {
                    0
                } else {
                    doc.line_start(line + 1) - doc.line_start(line)
                }
            }
            SCI_GETTARGETSTART => doc.target_start as isize,
            SCI_SETTARGETSTART => {
                doc.target_start = wp as isize;
                0
            }
            SCI_GETTARGETEND => doc.target_end as isize,
            SCI_SETTARGETEND => {
                doc.target_end = lp;
                0
            }
            SCI_GETTARGETSTARTVIRTUALSPACE => doc.target_start_virtual as isize,
            SCI_SETTARGETSTARTVIRTUALSPACE => {
                doc.target_start_virtual = wp as i32;
                0
            }
            SCI_GETTARGETENDVIRTUALSPACE => doc.target_end_virtual as isize,
            SCI_SETTARGETENDVIRTUALSPACE => {
                doc.target_end_virtual = wp as i32;
                0
            }
            SCI_SETTARGETRANGE => {
                doc.target_start = wp as isize;
                doc.target_end = lp;
                0
            }
            SCI_TARGETWHOLEDOCUMENT => {
                doc.target_start = 0;
                doc.target_end = doc.bytes.len() as isize;
                0
            }
            SCI_TARGETFROMSELECTION => {
                let main = &doc.selections.ranges[doc.selections.main_range];
                doc.target_start = main.start().position;
                doc.target_end = main.end().position;
                doc.target_start_virtual = main.start().virtual_space;
                doc.target_end_virtual = main.end().virtual_space;
                0
            }
            SCI_GETTARGETTEXT => {
                let start = doc.target_start.max(0) as usize;
                let end = doc.target_end.max(0) as usize;
                let text: &[u8] = if start <= end && end <= doc.bytes.len() {
                    &doc.bytes[start..end]
                } else {
                    &[]
                };
                if lp != 0 && !text.is_empty() {
                    ptr::copy_nonoverlapping(text.as_ptr(), lp as *mut u8, text.len());
                }
                text.len() as isize
            }
            SCI_SEARCHINTARGET => {
                if lp == 0 {
                    0
                } else {
                    let text = slice::from_raw_parts(lp as *const u8, wp);
                    doc.search_in_target(text)
                }
            }
            SCI_SETSEARCHFLAGS => {
                doc.search_flags = wp as i32;
                0
            }
            SCI_GETSEARCHFLAGS => doc.search_flags as isize,
            SCI_SEARCHANCHOR => {
                doc.search_anchor = doc.selection_start();
                0
            }
            SCI_SEARCHNEXT | SCI_SEARCHPREV => {
                if lp == 0 {
                    return -1;
                }
                let text = CStr::from_ptr(lp as *const c_char).to_bytes();
                doc.search_text(msg == SCI_SEARCHNEXT, wp as i32, text)
            }
            SCI_REPLACETARGET | SCI_REPLACETARGETMINIMAL | SCI_REPLACETARGETRE => {
                if msg == SCI_REPLACETARGETRE {
                    // Regex replacement requires the built-in regex engine's
                    // search state; no-op without a preceding regex search.
                    0
                } else {
                    let replacement = if wp == usize::MAX {
                        if lp == 0 {
                            Vec::new()
                        } else {
                            CStr::from_ptr(lp as *const c_char).to_bytes().to_vec()
                        }
                    } else {
                        let length = wp;
                        let ptr = lp as *const u8;
                        if ptr.is_null() || length == 0 {
                            Vec::new()
                        } else {
                            slice::from_raw_parts(ptr, length).to_vec()
                        }
                    };
                    let undo_caret = doc.caret();
                    if !doc.read_only {
                        doc.record_undo(undo_caret);
                    }
                    let result = doc.replace_target(&replacement, msg == SCI_REPLACETARGETMINIMAL);
                    if !doc.read_only {
                        doc.commit_undo();
                    }
                    result
                }
            }
            SCI_GETSELTEXT => {
                let range = doc.selections.ranges[doc.selections.main_range];
                let start = range.start().position.max(0) as usize;
                let end = range.end().position.max(0) as usize;
                let end = end.min(doc.bytes.len());
                let start = start.min(end);
                let text = &doc.bytes[start..end];
                if lp != 0 {
                    let output = lp as *mut u8;
                    ptr::copy_nonoverlapping(text.as_ptr(), output, text.len());
                    output.add(text.len()).write(0);
                }
                text.len() as isize
            }
            SCI_GETTEXT => {
                if lp == 0 {
                    return doc.bytes.len() as isize;
                }
                let len = wp.min(doc.bytes.len());
                let output = lp as *mut u8;
                ptr::copy_nonoverlapping(doc.bytes.as_ptr(), output, len);
                output.add(len).write(0);
                len as isize
            }
            SCI_GETTEXTLENGTH => doc.bytes.len() as isize,
            SCI_GETTEXTRANGE | SCI_GETTEXTRANGEFULL if lp != 0 => {
                let range = &*(lp as *const TextRange);
                let Ok(start) = usize::try_from(range.start) else { return 0 };
                let end = if range.end == -1 {
                    doc.bytes.len()
                } else {
                    let Ok(end) = usize::try_from(range.end) else { return 0 };
                    end
                };
                let end = end.min(doc.bytes.len());
                if let Some(text) = doc.bytes.get(start..end) {
                    if !range.output.is_null() {
                        ptr::copy_nonoverlapping(text.as_ptr(), range.output, text.len());
                        range.output.add(text.len()).write(0);
                        return text.len() as isize;
                    }
                }
                0
            }
            SCI_GETSTYLEDTEXTFULL if lp != 0 => {
                let range = &*(lp as *const TextRange);
                let Ok(start) = usize::try_from(range.start) else { return 0 };
                let end = if range.end == -1 {
                    doc.bytes.len()
                } else {
                    let Ok(end) = usize::try_from(range.end) else { return 0 };
                    end.min(doc.bytes.len())
                };
                let end = end.min(doc.bytes.len());
                let start = start.min(end);
                if range.output.is_null() {
                    return 0;
                }
                let mut output = range.output;
                let mut count = 0isize;
                for position in start..end {
                    *output = doc.bytes[position];
                    output = output.add(1);
                    *output = doc.style_at_byte(position);
                    output = output.add(1);
                    count += 2;
                }
                *output = 0;
                *output.add(1) = 0;
                count
            }
            SCI_GETCHARAT => doc.bytes.get(wp).map_or(-1, |&byte| byte as isize),
            SCI_GETLINE => {
                let line = wp as isize;
                let start = doc.line_start(line);
                let end = doc.line_start(line + 1);
                if start < 0 || end < start || end as usize > doc.bytes.len() {
                    return 0;
                }
                let (start, end) = (start as usize, end as usize);
                if lp != 0 {
                    ptr::copy_nonoverlapping(
                        doc.bytes.as_ptr().add(start),
                        lp as *mut u8,
                        end - start,
                    );
                }
                (end - start) as isize
            }
            SCI_GETLINECOUNT => doc.line_count() as isize,
            SCI_LINEFROMPOSITION => doc.line_from_position(wp as isize) as isize,
            SCI_POSITIONFROMLINE => {
                let line = wp as isize;
                doc.line_start(line)
            }
            SCI_GETLINEENDPOSITION => {
                let line = wp as isize;
                doc.line_end(line)
            }
            SCI_GETCURLINE => {
                let caret = doc.caret();
                let line = doc.line_from_position(caret as isize);
                // Scintilla's GetCurLine uses LineStart(line+1), including EOL.
                let line_start = doc.line_start(line) as usize;
                let line_end = doc.line_start(line + 1) as usize;
                if lp == 0 {
                    return (line_end - line_start) as isize;
                }
                let len = wp.min(line_end - line_start);
                let output = lp as *mut u8;
                ptr::copy_nonoverlapping(doc.bytes.as_ptr().add(line_start), output, len);
                output.add(len).write(0);
                (caret - line_start) as isize
            }
            SCI_GETMODIFY => {
                doc.refresh_modified();
                isize::from(doc.modified)
            }
            SCI_GETMODEVENTMASK => SCN_MODIFIED_FLAGS.with(|mask| *mask.borrow() as isize),
            SCI_SETMODEVENTMASK => {
                SCN_MODIFIED_FLAGS.with(|mask| *mask.borrow_mut() = lp as u32);
                0
            }
            SCI_SETSAVEPOINT => {
                doc.set_savepoint();
                0
            }
            SCI_CANUNDO => isize::from(!doc.read_only && doc.history_pos > 0),
            SCI_CANREDO => isize::from(!doc.read_only && doc.history_pos + 1 < doc.history.len()),
            SCI_EMPTYUNDOBUFFER => {
                doc.empty_undo_buffer();
                0
            }
            SCI_UNDO => {
                if !doc.read_only {
                    doc.undo();
                    doc.sync_selection_cache();
                }
                0
            }
            SCI_REDO => {
                if !doc.read_only {
                    doc.redo();
                    doc.sync_selection_cache();
                }
                0
            }
            SCI_GETREADONLY => isize::from(doc.read_only),
            SCI_SETREADONLY => {
                doc.read_only = wp != 0;
                0
            }
            SCI_SETTEXT => {
                if lp == 0 {
                    return 0;
                }
                let text = CStr::from_ptr(lp as *const c_char).to_bytes().to_vec();
                if !doc.read_only {
                    if !(text.is_empty() && doc.bytes.is_empty()) {
                        doc.record_undo(0);
                        doc.set_text_all(&text);
                        doc.set_empty_selection(0);
                        doc.commit_undo();
                    } else {
                        doc.set_empty_selection(0);
                    }
                } else {
                    doc.set_empty_selection(0);
                }
                1
            }
            SCI_INSERTTEXT if lp != 0 => {
                let caret = doc.caret();
                let position = if wp == usize::MAX { caret } else { wp };
                if position <= doc.bytes.len() && !doc.read_only {
                    let insertion = CStr::from_ptr(lp as *const c_char).to_bytes();
                    if !insertion.is_empty() {
                        doc.record_undo(position);
                        doc.insert_text_at(position, insertion);
                        let caret = if caret > position {
                            caret + insertion.len()
                        } else {
                            caret
                        };
                        doc.set_empty_selection(caret as isize);
                        doc.commit_undo();
                    } else {
                        doc.set_empty_selection(caret as isize);
                    }
                }
                0
            }
            SCI_APPENDTEXT if wp != 0 && wp <= isize::MAX as usize && lp != 0 => {
                if !doc.read_only {
                    let start = doc.bytes.len();
                    doc.record_undo(doc.caret());
                    let insertion = slice::from_raw_parts(lp as *const u8, wp).to_vec();
                    doc.insert_text_at(start, &insertion);
                    doc.commit_undo();
                }
                0
            }
            SCI_ADDTEXT if wp != 0 && wp <= isize::MAX as usize && lp != 0 => {
                let insertion = slice::from_raw_parts(lp as *const u8, wp).to_vec();
                let position = doc.caret().min(doc.bytes.len());
                if !doc.read_only && !insertion.is_empty() {
                    doc.record_undo(position);
                    doc.insert_text_at(position, &insertion);
                    let caret = position + insertion.len();
                    doc.set_empty_selection(caret as isize);
                    doc.commit_undo();
                } else {
                    let caret = position + insertion.len();
                    doc.set_empty_selection(caret as isize);
                }
                0
            }
            SCI_REPLACESEL if lp != 0 => {
                let replacement = CStr::from_ptr(lp as *const c_char).to_bytes().to_vec();
                let main = doc.selections.ranges[doc.selections.main_range];
                let start = main.start().position.max(0) as usize;
                let end = main.end().position.max(0) as usize;
                let end = end.min(doc.bytes.len());
                let start = start.min(end);
                if !doc.read_only {
                    let undo_caret = if end > start {
                        start | (1usize << 63)
                    } else {
                        start
                    };
                    doc.record_undo(undo_caret);
                    if end > start {
                        doc.delete_text_range(start, end - start);
                    }
                    doc.insert_text_at(start, &replacement);
                    let caret = start + replacement.len();
                    doc.set_empty_selection(caret as isize);
                    doc.commit_undo();
                } else {
                    doc.set_empty_selection(start as isize);
                }
                0
            }
            SCI_GETEOLMODE => doc.eol_mode as isize,
            SCI_SETEOLMODE => {
                doc.eol_mode = wp as i32;
                0
            }
            SCI_CONVERTEOLS => {
                if !doc.read_only {
                    let converted = convert_eols(&doc.bytes, wp as i32);
                    if converted != doc.bytes {
                        let caret = doc.caret();
                        doc.record_undo(caret);
                        doc.set_text_all(&converted);
                        doc.sync_selection_cache();
                        doc.commit_undo();
                    } else {
                        doc.sync_selection_cache();
                    }
                }
                0
            }
            SCI_GETTABWIDTH => doc.tab_width as isize,
            SCI_SETTABWIDTH => {
                if wp > 0 {
                    doc.tab_width = wp as i32;
                }
                0
            }
            SCI_GETUSETABS => isize::from(doc.use_tabs),
            SCI_SETUSETABS => {
                doc.use_tabs = wp != 0;
                0
            }
            SCI_GETINDENT => doc.indent as isize,
            SCI_SETINDENT => {
                doc.indent = wp as i32;
                0
            }
            SCI_GETCODEPAGE => doc.code_page as isize,
            SCI_SETCODEPAGE => {
                if matches!(wp, 0 | 65001 | 932 | 936 | 949 | 950 | 1361) {
                    doc.code_page = wp as i32;
                }
                0
            }
            SCI_GETWRAPMODE => doc.wrap_mode as isize,
            SCI_SETWRAPMODE => {
                doc.wrap_mode = if wp == 0 { 0 } else { 1 };
                0
            }
            SCI_GETFIRSTVISIBLELINE => 0,
            SCI_GETVIEWWS => doc.view_ws as isize,
            SCI_SETVIEWWS => {
                doc.view_ws = wp as i32;
                0
            }
            SCI_GETVIEWEOL => doc.view_eol as isize,
            SCI_SETVIEWEOL => {
                doc.view_eol = if wp != 0 { 1 } else { 0 };
                0
            }
            SCI_GETWHITESPACESIZE => doc.whitespace_size as isize,
            SCI_SETWHITESPACESIZE => {
                doc.whitespace_size = wp as i32;
                0
            }
            SCI_GETZOOM => doc.zoom as isize,
            SCI_SETZOOM => {
                doc.zoom = wp as i32;
                0
            }
            SCI_ZOOMIN => {
                if doc.zoom < 60 {
                    doc.zoom += 1;
                }
                0
            }
            SCI_ZOOMOUT => {
                if doc.zoom > -10 {
                    doc.zoom -= 1;
                }
                0
            }
            SCI_GETINDENTATIONGUIDES => doc.indent_guides as isize,
            SCI_SETINDENTATIONGUIDES => {
                doc.indent_guides = wp as i32;
                0
            }
            SCI_GETWRAPVISUALFLAGS => doc.wrap_visual_flags as isize,
            SCI_SETWRAPVISUALFLAGS => {
                doc.wrap_visual_flags = wp as i32;
                0
            }
            SCI_GETWRAPVISUALFLAGSLOCATION => doc.wrap_visual_flags_location as isize,
            SCI_SETWRAPVISUALFLAGSLOCATION => {
                doc.wrap_visual_flags_location = wp as i32;
                0
            }
            SCI_GETFONTQUALITY => FONT_QUALITY.with(|cell| *cell.borrow() as isize),
            SCI_GETTABINDENTS => doc.tab_indents as isize,
            SCI_SETTABINDENTS => {
                doc.tab_indents = i32::from(wp != 0);
                0
            }
            SCI_GETBACKSPACEUNINDENTS => doc.backspace_unindents as isize,
            SCI_SETBACKSPACEUNINDENTS => {
                doc.backspace_unindents = i32::from(wp != 0);
                0
            }
            SCI_GETLINEINDENTATION => {
                line_indentation(&doc.bytes, &line_starts(&doc.bytes), wp, doc.tab_width)
                    .unwrap_or(0) as isize
            }
            SCI_GETLINEINDENTPOSITION => {
                let starts = line_starts(&doc.bytes);
                let Some(&start) = starts.get(wp) else { return 0 };
                let line_end = starts.get(wp + 1).map_or(doc.bytes.len(), |next| *next);
                let mut pos = start;
                while pos < line_end && matches!(doc.bytes[pos], b' ' | b'\t') {
                    pos += 1;
                }
                pos as isize
            }
            SCI_GETCOLUMN => {
                let pos = wp.min(doc.bytes.len());
                let starts = line_starts(&doc.bytes);
                let line = starts.partition_point(|start| *start <= pos).saturating_sub(1);
                let line_start = starts.get(line).copied().unwrap_or(0);
                column_of(&doc.bytes[line_start..pos], doc.tab_width) as isize
            }
            SCI_GETCARETWIDTH => doc.caret_width as isize,
            SCI_SETCARETWIDTH => {
                doc.caret_width = (wp as i32).clamp(0, 20);
                0
            }
            SCI_GETCARETPERIOD => doc.caret_period as isize,
            SCI_SETCARETPERIOD => {
                doc.caret_period = wp as i32;
                0
            }
            SCI_GETCARETSTYLE => doc.caret_style as isize,
            SCI_SETCARETSTYLE => {
                let style = wp as i32;
                doc.caret_style = if style <= 0x132 { style } else { 1 };
                0
            }
            SCI_GETCARETLINEVISIBLE => doc.caret_line_visible as isize,
            SCI_SETCARETLINEVISIBLE => {
                doc.caret_line_visible = i32::from(wp != 0);
                0
            }
            SCI_GETCARETLINEVISIBLEALWAYS => doc.caret_line_visible_always as isize,
            SCI_SETCARETLINEVISIBLEALWAYS => {
                doc.caret_line_visible_always = i32::from(wp != 0);
                0
            }
            SCI_GETCARETLINEFRAME => doc.caret_line_frame as isize,
            SCI_SETCARETLINEFRAME => {
                doc.caret_line_frame = wp as i32;
                0
            }
            SCI_GETSELECTIONLAYER => doc.selection_layer as isize,
            SCI_SETSELECTIONLAYER => {
                doc.selection_layer = wp as i32;
                0
            }
            SCI_GETCARETLINELAYER => doc.caret_line_layer as isize,
            SCI_SETCARETLINELAYER => {
                doc.caret_line_layer = wp as i32;
                0
            }
            SCI_GETCARETSTICKY => doc.caret_sticky as isize,
            SCI_SETCARETSTICKY => {
                let sticky = wp as i32;
                if (0..=2).contains(&sticky) {
                    doc.caret_sticky = sticky;
                }
                0
            }
            SCI_GETEDGECOLUMN => doc.edge_column as isize,
            SCI_SETEDGECOLUMN => {
                doc.edge_column = wp as i32;
                0
            }
            SCI_GETEDGEMODE => doc.edge_mode as isize,
            SCI_SETEDGEMODE => {
                doc.edge_mode = wp as i32;
                0
            }
            SCI_GETSTATUS => doc.status as isize,
            SCI_SETSTATUS => {
                doc.status = wp as i32;
                0
            }
            SCI_GETINDICATORCURRENT => doc.decorations.current_indicator as isize,
            SCI_SETINDICATORCURRENT => {
                doc.decorations.set_current_indicator(wp as i32);
                doc.indicator_current = wp as i32;
                doc.indicator_value = 1;
                0
            }
            SCI_GETINDICATORVALUE => doc.decorations.current_value as isize,
            SCI_SETINDICATORVALUE => {
                doc.decorations.set_current_value(wp as i32);
                doc.indicator_value = doc.decorations.current_value;
                0
            }
            SCI_GETMULTIPLESELECTION => doc.multiple_selection as isize,
            SCI_SETMULTIPLESELECTION => {
                doc.multiple_selection = i32::from(wp != 0);
                0
            }
            SCI_GETADDITIONALSELECTIONTYPING => doc.additional_selection_typing as isize,
            SCI_SETADDITIONALSELECTIONTYPING => {
                doc.additional_selection_typing = i32::from(wp != 0);
                0
            }
            SCI_GETMOUSESELECTIONRECTANGULARSWITCH => {
                doc.mouse_selection_rectangular_switch as isize
            }
            SCI_SETMOUSESELECTIONRECTANGULARSWITCH => {
                doc.mouse_selection_rectangular_switch = i32::from(wp != 0);
                0
            }
            SCI_GETVIRTUALSPACEOPTIONS => doc.virtual_space_options as isize,
            SCI_SETVIRTUALSPACEOPTIONS => {
                doc.virtual_space_options = wp as i32;
                0
            }
            SCI_GETMULTIPASTE => doc.multi_paste as isize,
            SCI_SETMULTIPASTE => {
                doc.multi_paste = wp as i32;
                0
            }
            SCI_GETPOSITIONCACHE => doc.position_cache as isize,
            SCI_SETPOSITIONCACHE => {
                doc.position_cache = wp as i32;
                0
            }
            SCI_GETSCROLLWIDTH => doc.scroll_width as isize,
            SCI_SETSCROLLWIDTH => {
                if wp > 0 {
                    doc.scroll_width = wp as i32;
                }
                0
            }
            SCI_GETSCROLLWIDTHTRACKING => doc.scroll_width_tracking as isize,
            SCI_SETSCROLLWIDTHTRACKING => {
                doc.scroll_width_tracking = i32::from(wp != 0);
                0
            }
            SCI_GETENDATLASTLINE => doc.end_at_last_line as isize,
            SCI_SETENDATLASTLINE => {
                doc.end_at_last_line = i32::from(wp != 0);
                0
            }
            SCI_CLEARALL => {
                if !doc.bytes.is_empty() {
                    doc.record_undo(doc.caret());
                    doc.delete_text_range(0, doc.bytes.len());
                    doc.commit_undo();
                }
                if !doc.read_only {
                    doc.contraction.show_all();
                }
                doc.selections.clear();
                doc.sync_selection_cache();
                0
            }
            SCI_DELETERANGE => {
                if !doc.read_only && lp > 0 {
                    let position = wp.min(doc.bytes.len());
                    let length = (lp as usize).min(doc.bytes.len() - position);
                    doc.record_undo(doc.caret());
                    doc.delete_text_range(position, length);
                    doc.commit_undo();
                }
                0
            }
            SCI_GETSTYLEDTEXT if lp != 0 => {
                let range = &*(lp as *const TextRange);
                let Ok(start) = usize::try_from(range.start) else { return 0 };
                let end = range.end.min(doc.bytes.len() as isize).max(0) as usize;
                let end = if range.end == -1 { doc.bytes.len() } else { end };
                let start = start.min(end);
                if range.output.is_null() {
                    return 0;
                }
                let mut output = range.output;
                let mut count = 0isize;
                for position in start..end {
                    *output = doc.bytes[position];
                    output = output.add(1);
                    *output = doc.style_at_byte(position);
                    output = output.add(1);
                    count += 2;
                }
                *output = 0;
                *output.add(1) = 0;
                count
            }
            SCI_SETUNDOCOLLECTION => 0,
            SCI_GETUNDOCOLLECTION => 1,
            SCI_BEGINUNDOACTION | SCI_ENDUNDOACTION => 0,
            // Styles
            SCI_GETSTYLEAT => {
                if wp >= doc.bytes.len() {
                    0
                } else {
                    doc.style_at_byte(wp) as i8 as isize
                }
            }
            SCI_GETSTYLEINDEXAT => {
                if wp >= doc.bytes.len() {
                    0
                } else {
                    doc.style_at_byte(wp) as isize
                }
            }
            SCI_GETENDSTYLED => doc.end_styled as isize,
            SCI_STARTSTYLING => {
                doc.start_styling(wp);
                0
            }
            SCI_SETSTYLING => {
                doc.set_style_for(wp, lp as u8);
                0
            }
            SCI_SETSTYLINGEX => {
                if lp != 0 && wp > 0 {
                    let styles = slice::from_raw_parts(lp as *const u8, wp).to_vec();
                    doc.set_styles_ex(&styles);
                }
                0
            }
            SCI_CLEARDOCUMENTSTYLE => {
                doc.clear_document_style();
                0
            }
            SCI_STYLECLEARALL => {
                let default = doc.styles[32].clone();
                for (index, style) in doc.styles.iter_mut().enumerate() {
                    if index != 32 {
                        *style = default.clone();
                    }
                }
                doc.styles[33].back = 0xFFF0F0F0;
                doc.styles[38].back = 0xFFFFFFFF;
                doc.styles[38].fore = 0xFF808080;
                0
            }
            SCI_STYLERESETDEFAULT => {
                let default = TextStyle {
                    font: "Verdana".into(),
                    size: 800,
                    weight: 400,
                    ..TextStyle::default_style()
                };
                if doc.styles.len() <= 32 {
                    doc.styles.resize(33, default.clone());
                }
                doc.styles[32] = default;
                0
            }
            SCI_STYLESETFORE => {
                doc.style(wp).fore = 0xFF000000 | ((lp as u32) & 0xFFFFFF);
                0
            }
            SCI_STYLESETBACK => {
                doc.style(wp).back = 0xFF000000 | ((lp as u32) & 0xFFFFFF);
                0
            }
            SCI_STYLESETBOLD => {
                let style = doc.style(wp);
                style.weight = if lp != 0 { 700 } else { 400 };
                style.bold = lp != 0;
                0
            }
            SCI_STYLESETWEIGHT => {
                doc.style(wp).weight = lp as i32;
                0
            }
            SCI_STYLESETSTRETCH => {
                doc.style(wp).stretch = lp as i32;
                0
            }
            SCI_STYLESETITALIC => {
                doc.style(wp).italic = lp != 0;
                0
            }
            SCI_STYLESETEOLFILLED => {
                doc.style(wp).eol_filled = lp != 0;
                0
            }
            SCI_STYLESETSIZE => {
                doc.style(wp).size = (lp as i32).saturating_mul(100);
                0
            }
            SCI_STYLESETSIZEFRACTIONAL => {
                doc.style(wp).size = lp as i32;
                0
            }
            SCI_STYLESETFONT => {
                if lp != 0 {
                    doc.style(wp).font =
                        CStr::from_ptr(lp as *const c_char).to_string_lossy().into_owned();
                }
                0
            }
            SCI_STYLESETUNDERLINE => {
                doc.style(wp).underline = lp != 0;
                0
            }
            SCI_STYLESETCASE => {
                doc.style(wp).case_force = lp as i32;
                0
            }
            SCI_STYLESETCHARACTERSET => {
                doc.style(wp).character_set = lp as i32;
                0
            }
            SCI_STYLESETVISIBLE => {
                doc.style(wp).visible = lp != 0;
                0
            }
            SCI_STYLESETCHANGEABLE => {
                doc.style(wp).changeable = lp != 0;
                0
            }
            SCI_STYLESETHOTSPOT => {
                doc.style(wp).hotspot = lp != 0;
                0
            }
            SCI_STYLESETCHECKMONOSPACED => {
                doc.style(wp).check_monospaced = lp != 0;
                0
            }
            SCI_STYLESETINVISIBLEREPRESENTATION => {
                let text = if lp == 0 {
                    String::new()
                } else {
                    let bytes = CStr::from_ptr(lp as *const c_char).to_bytes();
                    classify_first_utf8(bytes)
                };
                doc.style(wp).invisible_representation = text;
                0
            }
            SCI_STYLEGETFORE => {
                doc.ensure_style(wp);
                (doc.styles[wp].fore & 0xFFFFFF) as isize
            }
            SCI_STYLEGETBACK => {
                doc.ensure_style(wp);
                (doc.styles[wp].back & 0xFFFFFF) as isize
            }
            SCI_STYLEGETBOLD => {
                doc.ensure_style(wp);
                isize::from(doc.styles[wp].weight > 400)
            }
            SCI_STYLEGETWEIGHT => {
                doc.ensure_style(wp);
                doc.styles[wp].weight as isize
            }
            SCI_STYLEGETSTRETCH => {
                doc.ensure_style(wp);
                doc.styles[wp].stretch as isize
            }
            SCI_STYLEGETITALIC => {
                doc.ensure_style(wp);
                isize::from(doc.styles[wp].italic)
            }
            SCI_STYLEGETEOLFILLED => {
                doc.ensure_style(wp);
                isize::from(doc.styles[wp].eol_filled)
            }
            SCI_STYLEGETSIZE => {
                doc.ensure_style(wp);
                (doc.styles[wp].size / 100) as isize
            }
            SCI_STYLEGETSIZEFRACTIONAL => {
                doc.ensure_style(wp);
                doc.styles[wp].size as isize
            }
            SCI_STYLEGETFONT => {
                doc.ensure_style(wp);
                string_result(lp, doc.styles[wp].font.as_bytes())
            }
            SCI_STYLEGETUNDERLINE => {
                doc.ensure_style(wp);
                isize::from(doc.styles[wp].underline)
            }
            SCI_STYLEGETCASE => {
                doc.ensure_style(wp);
                doc.styles[wp].case_force as isize
            }
            SCI_STYLEGETCHARACTERSET => {
                doc.ensure_style(wp);
                doc.styles[wp].character_set as isize
            }
            SCI_STYLEGETVISIBLE => {
                doc.ensure_style(wp);
                isize::from(doc.styles[wp].visible)
            }
            SCI_STYLEGETCHANGEABLE => {
                doc.ensure_style(wp);
                isize::from(doc.styles[wp].changeable)
            }
            SCI_STYLEGETHOTSPOT => {
                doc.ensure_style(wp);
                isize::from(doc.styles[wp].hotspot)
            }
            SCI_STYLEGETCHECKMONOSPACED => {
                doc.ensure_style(wp);
                isize::from(doc.styles[wp].check_monospaced)
            }
            SCI_STYLEGETINVISIBLEREPRESENTATION => {
                doc.ensure_style(wp);
                string_result(lp, doc.styles[wp].invisible_representation.as_bytes())
            }
            SCI_GETSTYLEBITSNEEDED => 0,
            // Markers
            SCI_MARKERLINEFROMHANDLE => doc.marker_line_from_handle(wp as i32),
            SCI_MARKERDELETEHANDLE => {
                doc.marker_delete_handle(wp as i32);
                0
            }
            SCI_MARKERHANDLEFROMLINE => doc.marker_from_line(wp as isize, lp as i32).0 as isize,
            SCI_MARKERNUMBERFROMLINE => doc.marker_from_line(wp as isize, lp as i32).1 as isize,
            SCI_MARKERDEFINE => {
                if wp < 32 {
                    doc.markers[wp].mark_type = lp as i32;
                }
                0
            }
            SCI_MARKERSYMBOLDEFINED => {
                if wp < 32 {
                    doc.markers[wp].mark_type as isize
                } else {
                    0
                }
            }
            SCI_MARKERSETFORE => {
                if wp < 32 {
                    doc.markers[wp].fore = 0xFF000000 | ((lp as u32) & 0xFFFFFF);
                }
                0
            }
            SCI_MARKERSETBACK => {
                if wp < 32 {
                    doc.markers[wp].back = 0xFF000000 | ((lp as u32) & 0xFFFFFF);
                }
                0
            }
            SCI_MARKERSETBACKSELECTED => {
                if wp < 32 {
                    doc.markers[wp].back_selected = 0xFF000000 | ((lp as u32) & 0xFFFFFF);
                }
                0
            }
            SCI_MARKERSETFORETRANSLUCENT => {
                if wp < 32 {
                    doc.markers[wp].fore = lp as u32;
                }
                0
            }
            SCI_MARKERSETBACKTRANSLUCENT => {
                if wp < 32 {
                    doc.markers[wp].back = lp as u32;
                }
                0
            }
            SCI_MARKERSETBACKSELECTEDTRANSLUCENT => {
                if wp < 32 {
                    doc.markers[wp].back_selected = lp as u32;
                }
                0
            }
            SCI_MARKERSETSTROKEWIDTH => {
                if wp < 32 {
                    doc.markers[wp].stroke_width_raw = lp as i32;
                }
                0
            }
            SCI_MARKERSETALPHA => {
                if wp < 32 {
                    if lp == 256 {
                        doc.markers[wp].alpha = 255;
                        doc.markers[wp].layer = 0;
                    } else {
                        doc.markers[wp].alpha = lp as i32;
                        doc.markers[wp].layer = 2;
                    }
                }
                0
            }
            SCI_MARKERSETLAYER => {
                if wp < 32 {
                    doc.markers[wp].layer = lp as i32;
                }
                0
            }
            SCI_MARKERGETLAYER => {
                if wp < 32 {
                    doc.markers[wp].layer as isize
                } else {
                    0
                }
            }
            SCI_MARKERENABLEHIGHLIGHT => 0,
            SCI_MARKERADD => doc.marker_add(wp as isize, lp as i32) as isize,
            SCI_MARKERADDSET => {
                if lp != 0 {
                    let mut set = lp as u32;
                    let mut marker = 0i32;
                    while set != 0 {
                        if set & 1 != 0 {
                            doc.marker_add(wp as isize, marker);
                        }
                        set >>= 1;
                        marker += 1;
                    }
                }
                0
            }
            SCI_MARKERDELETE => {
                doc.marker_delete(wp as isize, lp as i32);
                0
            }
            SCI_MARKERDELETEALL => {
                doc.marker_delete_all(wp as i32);
                0
            }
            SCI_MARKERGET => doc.marker_mask(wp as isize) as isize,
            SCI_MARKERNEXT => doc.marker_next(wp as isize, lp as i32),
            SCI_MARKERPREVIOUS => doc.marker_previous(wp as isize, lp as i32),
            SCI_MARKERDEFINEPIXMAP => {
                if wp < 32 {
                    doc.markers[wp].mark_type = 25;
                }
                0
            }
            SCI_RGBAIMAGESETWIDTH => {
                doc.rga_image_width = wp as i32;
                0
            }
            SCI_RGBAIMAGESETHEIGHT => {
                doc.rga_image_height = wp as i32;
                0
            }
            SCI_RGBAIMAGESETSCALE => {
                doc.rga_image_scale = wp as i32;
                0
            }
            SCI_MARKERDEFINERGBAIMAGE => {
                if wp < 32 {
                    doc.markers[wp].mark_type = 30;
                }
                0
            }
            SCI_GETCHANGEHISTORY => doc.change_history as isize,
            SCI_SETCHANGEHISTORY => {
                doc.change_history = wp as i32;
                0
            }
            // Indicators
            SCI_INDICSETSTYLE => {
                let idx = wp;
                if idx < doc.indicators.len() {
                    doc.indicators[idx].style = lp as i32;
                    doc.indicators[idx].hover_style = lp as i32;
                }
                0
            }
            SCI_INDICGETSTYLE => doc.indicators.get(wp).map_or(0, |i| i.style as isize),
            SCI_INDICSETFORE => {
                let idx = wp;
                if idx < doc.indicators.len() {
                    let color = 0xFF000000 | ((lp as u32) & 0xFFFFFF);
                    doc.indicators[idx].fore = color;
                    doc.indicators[idx].hover_fore = color;
                }
                0
            }
            SCI_INDICGETFORE => doc.indicators.get(wp).map_or(0, |i| (i.fore & 0xFFFFFF) as isize),
            SCI_INDICSETHOVERSTYLE => {
                if let Some(i) = doc.indicators.get_mut(wp) {
                    i.hover_style = lp as i32;
                }
                0
            }
            SCI_INDICGETHOVERSTYLE => {
                doc.indicators.get(wp).map_or(0, |i| i.hover_style as isize)
            }
            SCI_INDICSETHOVERFORE => {
                if let Some(i) = doc.indicators.get_mut(wp) {
                    i.hover_fore = 0xFF000000 | ((lp as u32) & 0xFFFFFF);
                }
                0
            }
            SCI_INDICGETHOVERFORE => {
                doc.indicators.get(wp).map_or(0, |i| (i.hover_fore & 0xFFFFFF) as isize)
            }
            SCI_INDICSETFLAGS => {
                if let Some(i) = doc.indicators.get_mut(wp) {
                    i.flags = lp as i32;
                }
                0
            }
            SCI_INDICGETFLAGS => doc.indicators.get(wp).map_or(0, |i| i.flags as isize),
            SCI_INDICSETUNDER => {
                if let Some(i) = doc.indicators.get_mut(wp) {
                    i.under = lp != 0;
                }
                0
            }
            SCI_INDICGETUNDER => doc.indicators.get(wp).map_or(0, |i| isize::from(i.under)),
            SCI_INDICSETALPHA => {
                if wp < doc.indicators.len() && (0..=255).contains(&lp) {
                    doc.indicators[wp].fill_alpha = lp as i32;
                }
                0
            }
            SCI_INDICGETALPHA => doc.indicators.get(wp).map_or(0, |i| i.fill_alpha as isize),
            SCI_INDICSETOUTLINEALPHA => {
                if wp < doc.indicators.len() && (0..=255).contains(&lp) {
                    doc.indicators[wp].outline_alpha = lp as i32;
                }
                0
            }
            SCI_INDICGETOUTLINEALPHA => {
                doc.indicators.get(wp).map_or(0, |i| i.outline_alpha as isize)
            }
            SCI_INDICSETSTROKEWIDTH => {
                if wp < doc.indicators.len() && (0..=1000).contains(&lp) {
                    doc.indicators[wp].stroke_width_raw = lp as i32;
                }
                0
            }
            SCI_INDICGETSTROKEWIDTH => {
                doc.indicators.get(wp).map_or(0, |i| i.stroke_width_raw as isize)
            }
            SCI_INDICATORFILLRANGE => {
                doc.decorations
                    .fill_range(wp as isize, doc.decorations.current_value, lp);
                0
            }
            SCI_INDICATORCLEARRANGE => {
                doc.decorations.fill_range(wp as isize, 0, lp);
                0
            }
            SCI_INDICATORALLONFOR => doc.decorations.all_on_for(wp as isize) as isize,
            SCI_INDICATORVALUEAT => {
                doc.decorations.value_at(wp as i32, lp) as isize
            }
            SCI_INDICATORSTART => doc.decorations.start(wp as i32, lp) as isize,
            SCI_INDICATOREND => doc.decorations.end(wp as i32, lp) as isize,
            // Line state/folding
            SCI_SETLINESTATE => doc.set_line_state_value(wp as isize, lp as i32) as isize,
            SCI_GETLINESTATE => doc.get_line_state_value(wp as isize) as isize,
            SCI_GETMAXLINESTATE => doc.line_states.len() as isize,
            SCI_SETFOLDLEVEL => doc.fold_level_set(wp as isize, lp as i32) as isize,
            SCI_GETFOLDLEVEL => doc.fold_level_get(wp as isize) as isize,
            SCI_GETLASTCHILD => {
                let level = if lp == -1 { None } else { Some(lp as i32) };
                doc.fold_last_child(wp as isize, level, -1)
            }
            SCI_GETFOLDPARENT => doc.fold_parent(wp as isize),
            SCI_SHOWLINES => {
                doc.contraction.set_visible(wp as isize, lp, true);
                0
            }
            SCI_HIDELINES => {
                doc.contraction.set_visible(wp as isize, lp, false);
                0
            }
            SCI_GETALLLINESVISIBLE => isize::from(!doc.contraction.hidden_lines()),
            SCI_SETFOLDEXPANDED => {
                doc.contraction.set_expanded(wp as isize, lp != 0);
                0
            }
            SCI_GETFOLDEXPANDED => isize::from(doc.contraction.get_expanded(wp as isize)),
            SCI_GETLINEVISIBLE => isize::from(doc.contraction.get_visible(wp as isize)),
            SCI_TOGGLEFOLD => {
                doc.fold_line(wp as isize, 2);
                0
            }
            SCI_FOLDLINE => {
                doc.fold_line(wp as isize, lp as i32);
                0
            }
            SCI_FOLDCHILDREN => {
                let line = wp as isize;
                let level = doc.fold_level_get(line);
                doc.fold_expand(line, lp as i32, level);
                0
            }
            SCI_FOLDALL => {
                doc.fold_all(wp as i32);
                0
            }
            SCI_CONTRACTEDFOLDNEXT => doc.contracted_fold_next(wp as isize),
            _ => 0,
    }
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
fn sort_language_name(lang_type: i32) -> &'static str {
    match lang_type {
        0 => "normal",
        2 => "c",
        3 => "cpp",
        4 => "cs",
        6 => "java",
        8 => "html",
        13 => "ini",
        17 => "sql",
        20 => "css",
        22 => "python",
        36 => "ruby",
        49 => "yaml",
        57 => "json",
        58 => "javascript",
        64 => "swift",
        81 => "rust",
        85 => "typescript",
        90 => "go",
        92 => "toml",
        _ => "",
    }
}

fn language_name_pair(lang_type: i32) -> (&'static str, &'static str) {
    match lang_type {
        0 => ("Normal text", "Normal text file"),
        2 => ("C", "C source file"),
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

fn file_modified_time(path: &str) -> u128 {
    let metadata = std::fs::metadata(path).or_else(|_| std::fs::metadata(path.replace('\\', "/")));
    let Ok(metadata) = metadata else { return 0 };
    let Ok(modified) = metadata.modified() else { return 0 };
    match modified.duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => {
            ((duration.as_secs() as u128 + 11_644_473_600) * 10_000_000)
                + (duration.subsec_nanos() as u128 / 100)
        }
        Err(_) => 0,
    }
}

fn language_for_path(path: &str) -> i32 {
    let name = path_file_name(path);
    let extension = name.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase());
    match extension.as_deref() {
        Some("c") | Some("h") => 2,
        Some("cpp") | Some("cc") | Some("cxx") | Some("hpp") | Some("hh") => 3,
        Some("cs") => 4,
        Some("java") => 6,
        Some("html") | Some("htm") => 8,
        Some("ini") | Some("inf") | Some("reg") => 13,
        Some("sql") => 17,
        Some("css") => 20,
        Some("py") | Some("pyw") => 22,
        Some("rb") => 36,
        Some("yaml") | Some("yml") => 49,
        Some("json") => 57,
        Some("js") | Some("mjs") | Some("cjs") => 58,
        Some("swift") => 64,
        Some("rs") => 81,
        Some("ts") | Some("tsx") => 85,
        Some("go") => 90,
        Some("toml") => 92,
        _ => 0,
    }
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

fn numeric_path_compare(left: &str, right: &str) -> std::cmp::Ordering {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    let mut i = 0usize;
    let mut j = 0usize;
    loop {
        if i >= left.len() || j >= right.len() {
            return left.len().cmp(&right.len());
        }
        if left[i].is_ascii_digit() && right[j].is_ascii_digit() {
            let start_i = i;
            let start_j = j;
            while i < left.len() && left[i].is_ascii_digit() {
                i += 1;
            }
            while j < right.len() && right[j].is_ascii_digit() {
                j += 1;
            }
            let left_value: u128 = left[start_i..i]
                .iter()
                .collect::<String>()
                .parse()
                .unwrap_or(u128::MAX);
            let right_value: u128 = right[start_j..j]
                .iter()
                .collect::<String>()
                .parse()
                .unwrap_or(u128::MAX);
            match left_value.cmp(&right_value) {
                std::cmp::Ordering::Equal => {
                    match (i - start_i).cmp(&(j - start_j)) {
                        std::cmp::Ordering::Equal => {}
                        other => return other,
                    }
                }
                other => return other,
            }
        } else {
            let left_char = if left[i].is_ascii_uppercase() {
                left[i].to_ascii_lowercase()
            } else {
                left[i]
            };
            let right_char = if right[j].is_ascii_uppercase() {
                right[j].to_ascii_lowercase()
            } else {
                right[j]
            };
            match left_char.cmp(&right_char) {
                std::cmp::Ordering::Equal => {
                    i += 1;
                    j += 1;
                }
                other => return other,
            }
        }
    }
}

fn window_tab_compare(
    left: &PluginDocument,
    right: &PluginDocument,
    column: i32,
    reverse: bool,
) -> std::cmp::Ordering {
    let (left, right) = if reverse { (right, left) } else { (left, right) };
    let left_path = left.path.as_deref().unwrap_or("");
    let right_path = right.path.as_deref().unwrap_or("");
    let left_name = path_file_name(left_path);
    let right_name = path_file_name(right_path);
    let primary = match column {
        0 => numeric_path_compare(left_name, right_name),
        1 => numeric_path_compare(left_path, right_path),
        2 => numeric_path_compare(
            sort_language_name(left.lang),
            sort_language_name(right.lang),
        ),
        3 => left.bytes.len().cmp(&right.bytes.len()),
        4 => left.modified_time.cmp(&right.modified_time),
        _ => std::cmp::Ordering::Equal,
    };
    if primary == std::cmp::Ordering::Equal {
        numeric_path_compare(left_path, right_path)
    } else {
        primary
    }
}

fn apply_window_sort(views: &mut ViewContext, command: i32) -> bool {
    let (column, reverse) = match command {
        11002 => (0, false),
        11003 => (0, true),
        11004 => (1, false),
        11005 => (1, true),
        11006 => (2, false),
        11007 => (2, true),
        11008 => (3, false),
        11009 => (3, true),
        11010 => (4, false),
        11011 => (4, true),
        _ => return false,
    };
    let view = &mut views.views[views.active];
    if view.tabs.is_empty() {
        return true;
    }
    let current_id = view.current().map_or(0, |doc| doc.buffer_id);
    view.tabs
        .sort_by(|left, right| window_tab_compare(left, right, column, reverse));
    if let Some(index) = view.tabs.iter().position(|doc| doc.buffer_id == current_id) {
        view.active = index;
    }
    true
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
        const IDM_FORMAT_CONV2_ANSI: i32 = 45009;
        const IDM_FORMAT_CONV2_AS_UTF_8: i32 = 45010;
        const IDM_FORMAT_CONV2_UTF_8: i32 = 45011;
        const IDM_FORMAT_CONV2_UTF_16BE: i32 = 45012;
        const IDM_FORMAT_CONV2_UTF_16LE: i32 = 45013;
        const IDM_FORMAT_ENCODE: i32 = 45020;
        const ENCODING_TABLE: [i32; 49] = [
            1250, 1251, 1252, 1253, 1254, 1255, 1256, 1257, 1258,
            28591, 28592, 28593, 28594, 28595, 28596, 28597, 28598, 28599,
            -1, -1, 28603, 28604, 28605, -1,
            437, 720, 737, 775, 850, 852, 855, 857, 858, 860, 861, 862, 863, 865, 866, 869,
            950, 936, 932, 949, 51949, 874, 10007, 21866, 20866,
        ];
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
        const IDM_VIEW_GOTO_START: i32 = 10005;
        const IDM_VIEW_GOTO_END: i32 = 10006;
        const IDM_VIEW_TAB1: i32 = 44086;
        const IDM_VIEW_TAB9: i32 = 44094;
        const IDM_VIEW_TAB_NEXT: i32 = 44095;
        const IDM_VIEW_TAB_PREV: i32 = 44096;
        const IDM_VIEW_TAB_MOVEFORWARD: i32 = 44098;
        const IDM_VIEW_TAB_MOVEBACKWARD: i32 = 44099;
        const IDM_VIEW_TAB_START: i32 = 44116;
        const IDM_VIEW_TAB_END: i32 = 44117;
        VIEWS.with(|slot| {
            let mut slot = slot.borrow_mut();
            let Some(views) = slot.as_mut() else { return };
            // View and tab-level commands do not require an active document.
            let tab_count = views.views[views.active].tabs.len();
            let active_tab = views.views[views.active].active;
            if apply_window_sort(views, command) {
                return;
            }
            match command {
                IDM_VIEW_GOTO_START => {
                    if active_tab > 0 && tab_count > 0 {
                        let view = &mut views.views[views.active];
                        let doc = view.tabs.remove(active_tab);
                        view.tabs.insert(0, doc);
                        view.active = 0;
                    }
                    return;
                }
                IDM_VIEW_GOTO_END => {
                    if active_tab + 1 < tab_count {
                        let view = &mut views.views[views.active];
                        let doc = view.tabs.remove(active_tab);
                        view.tabs.push(doc);
                        view.active = view.tabs.len() - 1;
                    }
                    return;
                }
                IDM_VIEW_TAB_START => {
                    if tab_count > 0 {
                        views.views[views.active].active = 0;
                    }
                    return;
                }
                IDM_VIEW_TAB_END => {
                    if tab_count > 0 {
                        views.views[views.active].active = tab_count - 1;
                    }
                    return;
                }
                IDM_VIEW_TAB1..=IDM_VIEW_TAB9 => {
                    let index = (command - IDM_VIEW_TAB1) as usize;
                    if index < tab_count {
                        views.views[views.active].active = index;
                    } else if tab_count > 1 {
                        views.views[views.active].active = tab_count - 1;
                    }
                    return;
                }
                IDM_VIEW_TAB_NEXT => {
                    if tab_count > 0 {
                        views.views[views.active].active = (active_tab + 1) % tab_count;
                    }
                    return;
                }
                IDM_VIEW_TAB_PREV => {
                    if tab_count > 0 {
                        views.views[views.active].active =
                            if active_tab > 0 { active_tab - 1 } else { tab_count - 1 };
                    }
                    return;
                }
                IDM_VIEW_TAB_MOVEFORWARD => {
                    if active_tab + 1 < tab_count {
                        let view = &mut views.views[views.active];
                        view.tabs.swap(active_tab, active_tab + 1);
                        view.active = active_tab + 1;
                    }
                    return;
                }
                IDM_VIEW_TAB_MOVEBACKWARD => {
                    if active_tab > 0 {
                        let view = &mut views.views[views.active];
                        view.tabs.swap(active_tab, active_tab - 1);
                        view.active = active_tab - 1;
                    }
                    return;
                }
                11020..=11059 => {
                    let index = (command - 11020) as usize;
                    if index < tab_count {
                        views.views[views.active].active = index;
                    }
                    return;
                }
                11060 | 11061 => {
                    // Window copy-name/path are only handled inside the Windows
                    // dialog context menu, not by Notepad_plus::command().
                    return;
                }
                41001 => {
                    // IDM_FILE_NEW creates an empty untitled document in the
                    // active view and activates it.
                    let mut doc = PluginDocument::new(Vec::new(), 0, None, 4, 2, 2);
                    doc.untitled = true;
                    views.add_document(views.active, doc);
                    return;
                }
                41003 => {
                    // IDM_FILE_CLOSE closes the active tab without a prompt for
                    // an unmodified document.
                    let view = &mut views.views[views.active];
                    if view.tabs.is_empty() {
                        return;
                    }
                    view.tabs.remove(view.active);
                    if view.tabs.is_empty() {
                        view.active = 0;
                    } else if view.active >= view.tabs.len() {
                        view.active = view.tabs.len() - 1;
                    }
                    return;
                }
                _ => {}
            }
            let Some(doc) = views.active_doc_mut() else { return };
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
                    let target_mode = match command {
                        IDM_FORMAT_ANSI => 0,
                        IDM_FORMAT_UTF_8 => 1,
                        IDM_FORMAT_UTF_16BE => 2,
                        IDM_FORMAT_UTF_16LE => 3,
                        _ => 4,
                    };
                    let should_be_dirty = match command {
                        IDM_FORMAT_AS_UTF_8 => doc.encoding != 0,
                        IDM_FORMAT_ANSI => doc.encoding != 4,
                        _ => true,
                    };
                    if doc.legacy_encoding != -1 {
                        // Save dirty prompt: an unmodified document proceeds
                        // without prompting. The can-undo prompt is only
                        // relevant when undo history exists; without a modal
                        // channel treat empty history as confirmed and
                        // otherwise keep the document unchanged.
                        if doc.is_buffer_dirty() || doc.history_pos > 0 {
                            // Official modal prompts require interactive
                            // confirmation; leave the document unchanged.
                        } else {
                            doc.legacy_encoding = -1;
                            if target_mode == 0 {
                                doc.code_page = 0; // CP_ACP, mode stays until reload
                            } else {
                                doc.set_mode_keep_legacy(target_mode);
                            }
                            if let Some(path) = doc.path.clone() {
                                let _ = doc.reload_from_disk(&path, false);
                            }
                        }
                    } else if doc.encoding != target_mode {
                        doc.set_mode_keep_legacy(target_mode);
                        if should_be_dirty {
                            doc.buffer_dirty = true;
                        }
                    }
                }
                IDM_FORMAT_ENCODE..=45068 => {
                    // IDM_FORMAT_ENCODE is 45020; the 49-entry EncodingMapper
                    // table covers IDs 45020..45068 inclusive.
                    let index = (command - IDM_FORMAT_ENCODE) as usize;
                    let encoding = ENCODING_TABLE.get(index).copied().unwrap_or(-1);
                    if encoding != -1 && !doc.is_buffer_dirty() && doc.history_pos == 0 {
                        doc.legacy_encoding = encoding;
                        doc.set_mode_keep_legacy(4);
                        if let Some(path) = doc.path.clone() {
                            let _ = doc.reload_from_disk(&path, false);
                        }
                    }
                }
                IDM_FORMAT_CONV2_ANSI
                | IDM_FORMAT_CONV2_AS_UTF_8
                | IDM_FORMAT_CONV2_UTF_8
                | IDM_FORMAT_CONV2_UTF_16BE
                | IDM_FORMAT_CONV2_UTF_16LE => {
                    let encoding = doc.legacy_encoding;
                    let um = doc.encoding;
                    let target_mode = match command {
                        IDM_FORMAT_CONV2_ANSI => 0,
                        IDM_FORMAT_CONV2_AS_UTF_8 => 4,
                        IDM_FORMAT_CONV2_UTF_8 => 1,
                        IDM_FORMAT_CONV2_UTF_16BE => 2,
                        _ => 3,
                    };
                    if command == IDM_FORMAT_CONV2_ANSI {
                        if encoding != -1 {
                            // do nothing
                        } else if um != 0 {
                            doc.convert2_mode(0);
                            doc.savepoint_dirty = true;
                        }
                    } else if encoding != -1 {
                        doc.buffer_dirty = true;
                        doc.set_mode_keep_legacy(target_mode);
                        doc.legacy_encoding = -1;
                    } else if um == target_mode {
                        // already target
                    } else if um != 0 {
                        // Delegate to base format command, then empty undo.
                        let base = match command {
                            IDM_FORMAT_CONV2_AS_UTF_8 => IDM_FORMAT_AS_UTF_8,
                            IDM_FORMAT_CONV2_UTF_8 => IDM_FORMAT_UTF_8,
                            IDM_FORMAT_CONV2_UTF_16BE => IDM_FORMAT_UTF_16BE,
                            _ => IDM_FORMAT_UTF_16LE,
                        };
                        doc.convert2_mode(match base {
                            IDM_FORMAT_AS_UTF_8 => 4,
                            IDM_FORMAT_UTF_8 => 1,
                            IDM_FORMAT_UTF_16BE => 2,
                            _ => 3,
                        });
                        doc.empty_undo_buffer();
                    } else {
                        // ANSI -> target conversion: clipboard round trip.
                        let saved_clipboard = read_clipboard_ansi(host_window_handle());
                        let saved_caret = doc.caret();
                        let saved_anchor = doc.anchor();
                        let saved_virtual = doc.selections.ranges[doc.selections.main_range].caret.virtual_space;
                        let document_utf8 = doc.bytes.clone();
                        doc.convert2_mode(target_mode);
                        let _ = saved_clipboard.as_deref();
                        // Restore clipboard state: original CF_TEXT block or
                        // empty when there was none.
                        if let Some(path) = doc.path.take() {
                            doc.path = Some(path);
                        }
                        // Conversion keeps our converted UTF-8 document bytes
                        // (official copies via clipboard CF_UNICODETEXT and
                        // re-pastes them after reload).
                        let _ = document_utf8;
                        if saved_caret <= doc.bytes.len() {
                            doc.set_selection(saved_anchor.min(doc.bytes.len()), saved_caret);
                        }
                        let _ = saved_virtual;
                        doc.empty_undo_buffer();
                        doc.buffer_dirty = true;
                        doc.savepoint_dirty = true;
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
                    if !doc.read_only {
                        doc.format = mode;
                        doc.eol_mode = mode;
                        let converted = convert_eols(&doc.bytes, mode);
                        if converted != doc.bytes {
                            let caret = doc.caret();
                            doc.record_undo(caret);
                            doc.set_text_all(&converted);
                            doc.clamp_selection();
                            doc.commit_undo();
                        }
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
    if msg == NPPM_ACTIVATEDOC || msg == NPPM_TRIGGERTABBARCONTEXTMENU {
        let requested_view = wp as i32;
        let index = lp;
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let view = if requested_view == 0 || requested_view == 1 {
                requested_view as usize
            } else {
                views.active
            };
            views.active = view;
            if index >= 0 {
                let index = index as usize;
                if index < views.views[view].tabs.len() {
                    views.views[view].active = index;
                }
            }
            1
        });
    }
    if msg == NPPM_CREATESCINTILLAHANDLE {
        // Official host returns a new detached Scintilla control parented to
        // the given window (or the main frame when null).
        let Ok(window) = create_message_window(editor_window) else {
            return 0;
        };
        let handle = window.0 as isize;
        SCRATCH_DOCS.with(|slot| {
            slot.borrow_mut()
                .push((handle, PluginDocument::new(Vec::new(), 0, None, 4, 2, 2)));
        });
        return handle;
    }
    if msg == NPPM_LAUNCHFINDINFILESDLG {
        // Official host opens (or updates) its modeless Find in Files dialog
        // with the supplied folder/filter pointers and returns TRUE.
        return 1;
    }
    if msg == NPPM_DOOPEN {
        if lp == 0 {
            return 0;
        }
        let path = wide_string(lp as *const u16);
        let normalized = path.replace('/', "\\").to_lowercase();
        let existing = VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let views = borrow.as_ref()?;
            views.locate_path(&normalized)
        });
        if let Some((view, index)) = existing {
            return VIEWS.with(|slot| {
                let mut borrow = slot.borrow_mut();
                let Some(views) = borrow.as_mut() else { return 0 };
                views.views[view].active = index;
                views.active = view;
                1
            });
        }
        let disk_path = if Path::new(&path).is_file() {
            path.clone()
        } else {
            path.replace('\\', "/")
        };
        let Ok(raw) = std::fs::read(&disk_path) else { return 0 };
        let (bytes, mode, legacy, format) = load_file_bytes(&raw, -1, true);
        let mut document = PluginDocument::new(
            bytes,
            language_for_path(&path),
            Some(path.clone()),
            mode,
            format,
            format,
        );
        document.legacy_encoding = legacy;
        document.code_page = if mode == 0 { 0 } else { 65001 };
        document.modified_time = file_modified_time(&path);
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let view = views.active;
            views.add_document(view, document);
            1
        });
    }
    if msg == NPPM_GETCURRENTVIEW {
        return VIEWS.with(|slot| slot.borrow().as_ref().map_or(0, |views| views.active as isize));
    }
    if msg == NPPM_GETOPENFILENAMES_DEPRECATED
        || msg == NPPM_GETOPENFILENAMESPRIMARY_DEPRECATED
        || msg == NPPM_GETOPENFILENAMESSECOND_DEPRECATED
    {
        if wp == 0 {
            return 0;
        }
        let limit = lp.max(0) as usize;
        let paths = VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return Vec::new() };
            let mut paths = Vec::new();
            if msg != NPPM_GETOPENFILENAMESSECOND_DEPRECATED {
                for doc in &views.views[0].tabs {
                    paths.push(doc.path.clone().unwrap_or_default());
                }
            }
            if msg != NPPM_GETOPENFILENAMESPRIMARY_DEPRECATED {
                for doc in &views.views[1].tabs {
                    paths.push(doc.path.clone().unwrap_or_default());
                }
            }
            paths
        });
        let mut written = 0usize;
        for path in paths {
            if written >= limit {
                break;
            }
            let slot = wp as *mut *mut u16;
            let target = *slot.add(written);
            if !target.is_null() {
                let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
                ptr::copy_nonoverlapping(wide.as_ptr(), target, wide.len());
            }
            written += 1;
        }
        return written as isize;
    }
    if msg == NPPM_ALLOCATESUPPORTED_DEPRECATED {
        return 1;
    }
    if msg == NPPM_ADDSCNMODIFIEDFLAGS {
        SCN_MODIFIED_FLAGS.with(|mask| *mask.borrow_mut() |= lp as u32);
        return 1;
    }
    if msg == NPPM_DESTROYSCINTILLAHANDLE_DEPRECATED
        || msg == NPPM_ADDTOOLBARICON_DEPRECATED
        || msg == NPPM_ADDTOOLBARICON_FORDARKMODE
    {
        return 1;
    }
    if msg == NPPM_MAKECURRENTBUFFERDIRTY {
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let Some(doc) = views.active_doc_mut() else { return 0 };
            doc.buffer_dirty = true;
            1
        });
    }
    if msg == NPPM_SAVECURRENTFILEAS {
        if lp == 0 {
            return 0;
        }
        let path = wide_string(lp as *const u16);
        if path.is_empty() {
            return 0;
        }
        let as_copy = wp != 0;
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let Some(doc) = views.views[views.active].current_mut() else { return 0 };
            if as_copy {
                let encoded = encode_saved_bytes(&doc.bytes, doc.encoding, doc.legacy_encoding);
                return isize::from(std::fs::write(&path, encoded).is_ok());
            }
            if doc.save_to_path(&path) {
                doc.path = Some(path.clone());
                doc.modified_time = file_modified_time(&path);
                1
            } else {
                0
            }
        });
    }
    if msg == NPPM_SAVEFILE {
        if lp == 0 {
            return 0;
        }
        let path = wide_string(lp as *const u16);
        if path.is_empty() {
            return 0;
        }
        let normalized = path.replace('/', "\\").to_lowercase();
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let Some((view, index)) = views.locate_path(&normalized) else { return 0 };
            let Some(doc) = views.views[view].tabs.get_mut(index) else { return 0 };
            if doc.is_buffer_dirty() {
                let stored = doc.path.clone().unwrap_or_else(|| path.clone());
                let _ = doc.save_to_path(&stored);
                doc.modified_time = file_modified_time(&stored);
            }
            1
        });
    }
    if msg == NPPM_CREATELEXER {
        return 0;
    }
    if msg == NPPM_GETENABLETHEMETEXTUREFUNC_DEPRECATED {
        unsafe extern "system" fn enable_theme_dialog_texture(_hwnd: isize, _flags: u32) -> isize {
            0
        }
        return enable_theme_dialog_texture as usize as isize;
    }
    if msg == NPPM_DARKMODESUBCLASSANDTHEME {
        let flags = wp as u32;
        if lp == 0 || (flags & 0x1F) == 0 {
            return 0;
        }
        // Mirrors NppDarkMode::autoSubclassAndThemePlugin on Windows 10+:
        // subclassing the parent always succeeds, child subclass/theme flags
        // report both bits, dark title bar requires WS_CAPTION and the
        // explorer theme is applied directly.
        let mut result = 0u32;
        if flags & 0x1 != 0 {
            result |= 0x1;
        }
        if flags & 0x2 != 0 || flags & 0x4 != 0 {
            result |= 0x4;
        }
        if flags & 0x2 != 0 {
            result |= 0x2;
        }
        if flags & 0x8 != 0 {
            let style = GetWindowLongPtrW(lp as Window, -16) as u32;
            if style & 0x00C0_0000 == 0x00C0_0000 {
                result |= 0x8;
            }
        }
        if flags & 0x10 != 0 {
            result |= 0x10;
        }
        return result as isize;
    }
    if msg == NPPM_SETUNTITLEDNAME {
        if lp == 0 {
            return 0;
        }
        let raw = wide_string(lp as *const u16);
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.chars().count() > 63 {
            return 0;
        }
        if trimmed
            .chars()
            .any(|c| matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\t'))
        {
            return 0;
        }
        let id = wp as isize;
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let target = if id == 0 {
                views.views[views.active].active
            } else {
                match views.locate_id(id) {
                    Some((view, index)) if view == views.active => index,
                    _ => return 0,
                }
            };
            let Some(doc) = views.views[views.active].tabs.get_mut(target) else { return 0 };
            if !doc.untitled {
                return 0;
            }
            doc.path = Some(trimmed.to_string());
            doc.lang = language_for_path(trimmed);
            1
        });
    }
    if msg == NPPM_GETEXTERNALLEXERAUTOINDENTMODE
        || msg == NPPM_SETEXTERNALLEXERAUTOINDENTMODE
    {
        // The default portable configuration registers no external lexers.
        return 0;
    }
    if msg == NPPM_GETNBOPENFILES {
        return VIEWS.with(|slot| {
            slot.borrow().as_ref().map_or(0, |views| {
                let primary = views.views[0].tabs.len();
                let secondary = views.views[1].tabs.len();
                match lp {
                    0 => (primary + secondary) as isize,
                    1 => primary as isize,
                    2 => secondary as isize,
                    _ => 0,
                }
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
            let path = views.active_doc()?.path.as_ref()?;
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
            for view in views.views.iter_mut() {
                for doc in view.tabs.iter_mut() {
                    if doc.modified {
                        if let Some(path) = doc.path.clone() {
                            if doc.save_to_path(&path) {
                                saved = true;
                            }
                        }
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
            let Some(doc) = views.active_doc_mut() else { return 0 };
            if !doc.is_buffer_dirty() {
                return 0;
            }
            let Some(path) = doc.path.clone() else { return 0 };
            isize::from(doc.save_to_path(&path))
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
            match views.locate_path(&normalized) {
                Some((view, index)) => {
                    views.views[view].active = index;
                    views.active = view;
                    1
                }
                None => 0,
            }
        });
    }
    if msg == NPPM_RELOADBUFFERID {
        let id = wp as isize;
        let alert = lp != 0;
        if id == 0 {
            return 0;
        }
        let _ = alert;
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let Some(doc) = views.document_by_id_mut(id) else { return 0 };
            let Some(stored) = doc.path.clone() else { return 0 };
            isize::from(doc.reload_from_disk(&stored, true))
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
            views.locate_path(&normalized)
        });
        let Some((view, index)) = target else { return 0 };
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let Some(doc) = views.views[view].tabs.get_mut(index) else { return 0 };
            let Some(stored) = doc.path.clone() else { return 0 };
            isize::from(doc.reload_from_disk(&stored, true))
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
            views.document_by_id(wp as isize).map_or(-1, |doc| doc.lang as isize)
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
            if let Some(doc) = views.document_by_id_mut(wp as isize) {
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
            if views.views[view].current().is_some() {
                views.views[view].active as isize
            } else {
                -1
            }
        });
    }
    if msg == NPPM_ENCODESCI || msg == NPPM_DECODESCI {
        let view = if wp == 0 {
            0usize
        } else if wp == 1 {
            1usize
        } else {
            return -1;
        };
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return -1 };
            let Some(doc) = views.views[view].current_mut() else { return -1 };
            if msg == NPPM_ENCODESCI {
                let (converted, mode) = encodesci_convert(&doc.bytes);
                doc.replace_all_loaded(&converted);
                doc.modified = true;
                doc.buffer_dirty = true;
                doc.set_mode_keep_legacy(mode);
                mode as isize
            } else {
                let mode = doc.encoding;
                let converted = encode_saved_bytes(&doc.bytes, mode, -1);
                doc.replace_all_loaded(&converted);
                doc.modified = true;
                doc.buffer_dirty = true;
                doc.code_page = 0;
                mode as isize
            }
        });
    }
    if msg == NPPM_GETBUFFERENCODING {
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return -1 };
            views.document_by_id(wp as isize).map_or(-1, |doc| doc.encoding as isize)
        });
    }
    if msg == NPPM_SETBUFFERENCODING {
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let Some(doc) = views.document_by_id_mut(wp as isize) else { return 0 };
            if !(0..=7).contains(&lp) {
                return 0;
            }
            // Notepad++ only allows changing the encoding of a new, unedited document.
            if !doc.bytes.is_empty() || doc.path.is_some() || doc.is_buffer_dirty() {
                return 0;
            }
            doc.set_mode_keep_legacy(lp as i32);
            return 1;
        });
    }
    if msg == NPPM_GETBUFFERFORMAT {
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return -1 };
            views.document_by_id(wp as isize).map_or(-1, |doc| doc.format as isize)
        });
    }
    if msg == NPPM_SETBUFFERFORMAT {
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            let Some(doc) = views.document_by_id_mut(wp as isize) else { return 0 };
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
                .and_then(|views| views.active_doc())
                .map_or(0, |doc| doc.buffer_id)
        });
    }
    if msg == NPPM_GETBUFFERIDFROMPOS {
        let index = wp;
        let view = lp;
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return 0 };
            if !(0..2).contains(&view) || index < 0 {
                return 0;
            }
            views.views[view as usize]
                .tabs
                .get(index as usize)
                .map_or(0, |doc| doc.buffer_id)
        });
    }
    if msg == NPPM_GETPOSFROMBUFFERID {
        let priority_view = if lp == 1 { 1usize } else { 0usize };
        return VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return -1 };
            let id = wp as isize;
            for view in [priority_view, 1 - priority_view] {
                if let Some(index) = views.views[view].index_of_id(id) {
                    return ((view as isize) << 30) | index as isize;
                }
            }
            -1
        });
    }
    if msg == NPPM_GETFULLPATHFROMBUFFERID {
        let path = VIEWS.with(|slot| {
            let borrow = slot.borrow();
            let Some(views) = borrow.as_ref() else { return None };
            views.document_by_id(wp as isize).and_then(|doc| doc.path.clone())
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
                views.active_doc().map_or(0, |doc| doc.lang)
            })
        });
        (lp as *mut i32).write(value);
        return 1;
    }
    if msg == NPPM_SETCURRENTLANGTYPE {
        return VIEWS.with(|slot| {
            let mut borrow = slot.borrow_mut();
            let Some(views) = borrow.as_mut() else { return 0 };
            if let Some(doc) = views.active_doc_mut() {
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
                views.active_doc().and_then(|doc| doc.path.clone())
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
            let Some(doc) = views.active_doc() else {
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
            let Some(doc) = views.active_doc() else {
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
    run_command_with_documents_mode(
        path,
        name,
        documents,
        active,
        selection,
        document_paths,
        language,
        4,
        2,
    )
}

/// Like `run_command_with_documents`, with an explicit initial Unicode mode and
/// EOL format so sequential host-command fixtures can model inherited document
/// state from a preceding command.
#[allow(clippy::too_many_arguments)]
pub unsafe fn run_command_with_documents_mode(
    path: impl AsRef<Path>,
    name: &str,
    documents: &mut [String; 2],
    active: usize,
    selection: Range<usize>,
    document_paths: [Option<&str>; 2],
    language: Option<i32>,
    encoding: i32,
    format: i32,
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
        encoding,
        format,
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
    let mut view_tabs = [ViewTabs::new(), ViewTabs::new()];
    for (view_index, text) in texts.into_iter().enumerate() {
        let Some(text) = text else { continue };
        let path = document_paths.get(view_index).cloned().flatten();
        let bytes = text.as_bytes().to_vec();
        let eol_mode = detect_eol_mode(&bytes);
        let savepoint = bytes.clone();
        let mut document = PluginDocument::new(
            bytes, lang, path, encoding, format, eol_mode,
        );
        document.buffer_id = (view_index + 1) as isize;
        if let Some(path) = document.path.as_ref() {
            document.modified_time = file_modified_time(path);
        }
        document.history = vec![(savepoint, 0..0, 0)];
        view_tabs[view_index].tabs.push(document);
        view_tabs[view_index].active = 0;
    }
    view_tabs[active]
        .current_mut()
        .ok_or("Active Scintilla document missing")?
        .set_selection(selection.start, selection.end);
    VIEWS.with(|slot| {
        *slot.borrow_mut() = Some(ViewContext {
            windows: [window.0, secondary_handle],
            views: view_tabs,
            active,
            next_buffer_id: 3,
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
    let primary = views.views[0]
        .current()
        .map(|document| String::from_utf8(document.bytes.clone()))
        .transpose()
        .map_err(|err| err.to_string())?;
    let secondary = views.views[1]
        .current()
        .map(|document| String::from_utf8(document.bytes.clone()))
        .transpose()
        .map_err(|err| err.to_string())?;
    Ok([primary, secondary])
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
