#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

// pub const SDLK_UNKNOWN: u32 = 0;
pub const SDLK_RETURN: u32 = 13;
pub const SDLK_ESCAPE: u32 = 27;
pub const SDLK_BACKSPACE: u32 = 8;
pub const SDLK_TAB: u32 = 9;
pub const SDLK_SPACE: u32 = 32;
// pub const SDLK_EXCLAIM: u32 = 33;
// pub const SDLK_QUOTEDBL: u32 = 34;
// pub const SDLK_HASH: u32 = 35;
// pub const SDLK_PERCENT: u32 = 37;
// pub const SDLK_DOLLAR: u32 = 36;
// pub const SDLK_AMPERSAND: u32 = 38;
pub const SDLK_QUOTE: u32 = 39;
// pub const SDLK_LEFTPAREN: u32 = 40;
// pub const SDLK_RIGHTPAREN: u32 = 41;
// pub const SDLK_ASTERISK: u32 = 42;
// pub const SDLK_PLUS: u32 = 43;
pub const SDLK_COMMA: u32 = 44;
pub const SDLK_MINUS: u32 = 45;
pub const SDLK_PERIOD: u32 = 46;
pub const SDLK_SLASH: u32 = 47;
pub const SDLK_0: u32 = 48;
pub const SDLK_1: u32 = 49;
pub const SDLK_2: u32 = 50;
pub const SDLK_3: u32 = 51;
pub const SDLK_4: u32 = 52;
pub const SDLK_5: u32 = 53;
pub const SDLK_6: u32 = 54;
pub const SDLK_7: u32 = 55;
pub const SDLK_8: u32 = 56;
pub const SDLK_9: u32 = 57;
// pub const SDLK_COLON: u32 = 58;
pub const SDLK_SEMICOLON: u32 = 59;
// pub const SDLK_LESS: u32 = 60;
pub const SDLK_EQUALS: u32 = 61;
// pub const SDLK_GREATER: u32 = 62;
// pub const SDLK_QUESTION: u32 = 63;
// pub const SDLK_AT: u32 = 64;
pub const SDLK_LEFTBRACKET: u32 = 91;
pub const SDLK_BACKSLASH: u32 = 92;
pub const SDLK_RIGHTBRACKET: u32 = 93;
// pub const SDLK_CARET: u32 = 94;
// pub const SDLK_UNDERSCORE: u32 = 95;
pub const SDLK_BACKQUOTE: u32 = 96;
pub const SDLK_a: u32 = 97;
pub const SDLK_b: u32 = 98;
pub const SDLK_c: u32 = 99;
pub const SDLK_d: u32 = 100;
pub const SDLK_e: u32 = 101;
pub const SDLK_f: u32 = 102;
pub const SDLK_g: u32 = 103;
pub const SDLK_h: u32 = 104;
pub const SDLK_i: u32 = 105;
pub const SDLK_j: u32 = 106;
pub const SDLK_k: u32 = 107;
pub const SDLK_l: u32 = 108;
pub const SDLK_m: u32 = 109;
pub const SDLK_n: u32 = 110;
pub const SDLK_o: u32 = 111;
pub const SDLK_p: u32 = 112;
pub const SDLK_q: u32 = 113;
pub const SDLK_r: u32 = 114;
pub const SDLK_s: u32 = 115;
pub const SDLK_t: u32 = 116;
pub const SDLK_u: u32 = 117;
pub const SDLK_v: u32 = 118;
pub const SDLK_w: u32 = 119;
pub const SDLK_x: u32 = 120;
pub const SDLK_y: u32 = 121;
pub const SDLK_z: u32 = 122;
pub const SDLK_CAPSLOCK: u32 = 1073741881;
pub const SDLK_F1: u32 = 1073741882;
pub const SDLK_F2: u32 = 1073741883;
pub const SDLK_F3: u32 = 1073741884;
pub const SDLK_F4: u32 = 1073741885;
pub const SDLK_F5: u32 = 1073741886;
pub const SDLK_F6: u32 = 1073741887;
pub const SDLK_F7: u32 = 1073741888;
pub const SDLK_F8: u32 = 1073741889;
pub const SDLK_F9: u32 = 1073741890;
pub const SDLK_F10: u32 = 1073741891;
pub const SDLK_F11: u32 = 1073741892;
pub const SDLK_F12: u32 = 1073741893;
// pub const SDLK_PRINTSCREEN: u32 = 1073741894;
pub const SDLK_SCROLLLOCK: u32 = 1073741895;
// pub const SDLK_PAUSE: u32 = 1073741896;
pub const SDLK_INSERT: u32 = 1073741897;
pub const SDLK_HOME: u32 = 1073741898;
pub const SDLK_PAGEUP: u32 = 1073741899;
pub const SDLK_DELETE: u32 = 127;
pub const SDLK_END: u32 = 1073741901;
pub const SDLK_PAGEDOWN: u32 = 1073741902;
pub const SDLK_RIGHT: u32 = 1073741903;
pub const SDLK_LEFT: u32 = 1073741904;
pub const SDLK_DOWN: u32 = 1073741905;
pub const SDLK_UP: u32 = 1073741906;
pub const SDLK_NUMLOCKCLEAR: u32 = 1073741907;
// pub const SDLK_KP_DIVIDE: u32 = 1073741908;
pub const SDLK_KP_MULTIPLY: u32 = 1073741909;
pub const SDLK_KP_MINUS: u32 = 1073741910;
pub const SDLK_KP_PLUS: u32 = 1073741911;
pub const SDLK_KP_ENTER: u32 = 1073741912;
pub const SDLK_KP_1: u32 = 1073741913;
pub const SDLK_KP_2: u32 = 1073741914;
pub const SDLK_KP_3: u32 = 1073741915;
pub const SDLK_KP_4: u32 = 1073741916;
pub const SDLK_KP_5: u32 = 1073741917;
pub const SDLK_KP_6: u32 = 1073741918;
pub const SDLK_KP_7: u32 = 1073741919;
pub const SDLK_KP_8: u32 = 1073741920;
pub const SDLK_KP_9: u32 = 1073741921;
pub const SDLK_KP_0: u32 = 1073741922;
pub const SDLK_KP_PERIOD: u32 = 1073741923;
// pub const SDLK_APPLICATION: u32 = 1073741925;
// pub const SDLK_POWER: u32 = 1073741926;
// pub const SDLK_KP_EQUALS: u32 = 1073741927;
// pub const SDLK_F13: u32 = 1073741928;
// pub const SDLK_F14: u32 = 1073741929;
// pub const SDLK_F15: u32 = 1073741930;
// pub const SDLK_F16: u32 = 1073741931;
// pub const SDLK_F17: u32 = 1073741932;
// pub const SDLK_F18: u32 = 1073741933;
// pub const SDLK_F19: u32 = 1073741934;
// pub const SDLK_F20: u32 = 1073741935;
// pub const SDLK_F21: u32 = 1073741936;
// pub const SDLK_F22: u32 = 1073741937;
// pub const SDLK_F23: u32 = 1073741938;
// pub const SDLK_F24: u32 = 1073741939;
// pub const SDLK_EXECUTE: u32 = 1073741940;
// pub const SDLK_HELP: u32 = 1073741941;
// pub const SDLK_MENU: u32 = 1073741942;
// pub const SDLK_SELECT: u32 = 1073741943;
// pub const SDLK_STOP: u32 = 1073741944;
// pub const SDLK_AGAIN: u32 = 1073741945;
// pub const SDLK_UNDO: u32 = 1073741946;
// pub const SDLK_CUT: u32 = 1073741947;
// pub const SDLK_COPY: u32 = 1073741948;
// pub const SDLK_PASTE: u32 = 1073741949;
// pub const SDLK_FIND: u32 = 1073741950;
// pub const SDLK_MUTE: u32 = 1073741951;
// pub const SDLK_VOLUMEUP: u32 = 1073741952;
// pub const SDLK_VOLUMEDOWN: u32 = 1073741953;
// pub const SDLK_KP_COMMA: u32 = 1073741957;
// pub const SDLK_KP_EQUALSAS400: u32 = 1073741958;
// pub const SDLK_ALTERASE: u32 = 1073741977;
// pub const SDLK_SYSREQ: u32 = 1073741978;
// pub const SDLK_CANCEL: u32 = 1073741979;
// pub const SDLK_CLEAR: u32 = 1073741980;
// pub const SDLK_PRIOR: u32 = 1073741981;
pub const SDLK_RETURN2: u32 = 1073741982;
// pub const SDLK_SEPARATOR: u32 = 1073741983;
// pub const SDLK_OUT: u32 = 1073741984;
// pub const SDLK_OPER: u32 = 1073741985;
// pub const SDLK_CLEARAGAIN: u32 = 1073741986;
// pub const SDLK_CRSEL: u32 = 1073741987;
// pub const SDLK_EXSEL: u32 = 1073741988;
// pub const SDLK_KP_00: u32 = 1073742000;
// pub const SDLK_KP_000: u32 = 1073742001;
// pub const SDLK_THOUSANDSSEPARATOR: u32 = 1073742002;
// pub const SDLK_DECIMALSEPARATOR: u32 = 1073742003;
// pub const SDLK_CURRENCYUNIT: u32 = 1073742004;
// pub const SDLK_CURRENCYSUBUNIT: u32 = 1073742005;
// pub const SDLK_KP_LEFTPAREN: u32 = 1073742006;
// pub const SDLK_KP_RIGHTPAREN: u32 = 1073742007;
// pub const SDLK_KP_LEFTBRACE: u32 = 1073742008;
// pub const SDLK_KP_RIGHTBRACE: u32 = 1073742009;
// pub const SDLK_KP_TAB: u32 = 1073742010;
// pub const SDLK_KP_BACKSPACE: u32 = 1073742011;
// pub const SDLK_KP_A: u32 = 1073742012;
// pub const SDLK_KP_B: u32 = 1073742013;
// pub const SDLK_KP_C: u32 = 1073742014;
// pub const SDLK_KP_D: u32 = 1073742015;
// pub const SDLK_KP_E: u32 = 1073742016;
// pub const SDLK_KP_F: u32 = 1073742017;
// pub const SDLK_KP_XOR: u32 = 1073742018;
// pub const SDLK_KP_POWER: u32 = 1073742019;
// pub const SDLK_KP_PERCENT: u32 = 1073742020;
// pub const SDLK_KP_LESS: u32 = 1073742021;
// pub const SDLK_KP_GREATER: u32 = 1073742022;
// pub const SDLK_KP_AMPERSAND: u32 = 1073742023;
// pub const SDLK_KP_DBLAMPERSAND: u32 = 1073742024;
// pub const SDLK_KP_VERTICALBAR: u32 = 1073742025;
// pub const SDLK_KP_DBLVERTICALBAR: u32 = 1073742026;
// pub const SDLK_KP_COLON: u32 = 1073742027;
// pub const SDLK_KP_HASH: u32 = 1073742028;
// pub const SDLK_KP_SPACE: u32 = 1073742029;
// pub const SDLK_KP_AT: u32 = 1073742030;
// pub const SDLK_KP_EXCLAM: u32 = 1073742031;
// pub const SDLK_KP_MEMSTORE: u32 = 1073742032;
// pub const SDLK_KP_MEMRECALL: u32 = 1073742033;
// pub const SDLK_KP_MEMCLEAR: u32 = 1073742034;
// pub const SDLK_KP_MEMADD: u32 = 1073742035;
// pub const SDLK_KP_MEMSUBTRACT: u32 = 1073742036;
// pub const SDLK_KP_MEMMULTIPLY: u32 = 1073742037;
// pub const SDLK_KP_MEMDIVIDE: u32 = 1073742038;
// pub const SDLK_KP_PLUSMINUS: u32 = 1073742039;
// pub const SDLK_KP_CLEAR: u32 = 1073742040;
// pub const SDLK_KP_CLEARENTRY: u32 = 1073742041;
// pub const SDLK_KP_BINARY: u32 = 1073742042;
// pub const SDLK_KP_OCTAL: u32 = 1073742043;
// pub const SDLK_KP_DECIMAL: u32 = 1073742044;
// pub const SDLK_KP_HEXADECIMAL: u32 = 1073742045;
pub const SDLK_LCTRL: u32 = 1073742048;
pub const SDLK_LSHIFT: u32 = 1073742049;
pub const SDLK_LALT: u32 = 1073742050;
// pub const SDLK_LGUI: u32 = 1073742051;
// pub const SDLK_RCTRL: u32 = 1073742052;
pub const SDLK_RSHIFT: u32 = 1073742053;
// pub const SDLK_RALT: u32 = 1073742054;
// pub const SDLK_RGUI: u32 = 1073742055;
// pub const SDLK_MODE: u32 = 1073742081;
// pub const SDLK_AUDIONEXT: u32 = 1073742082;
// pub const SDLK_AUDIOPREV: u32 = 1073742083;
// pub const SDLK_AUDIOSTOP: u32 = 1073742084;
// pub const SDLK_AUDIOPLAY: u32 = 1073742085;
// pub const SDLK_AUDIOMUTE: u32 = 1073742086;
// pub const SDLK_MEDIASELECT: u32 = 1073742087;
// pub const SDLK_WWW: u32 = 1073742088;
// pub const SDLK_MAIL: u32 = 1073742089;
// pub const SDLK_CALCULATOR: u32 = 1073742090;
// pub const SDLK_COMPUTER: u32 = 1073742091;
// pub const SDLK_AC_SEARCH: u32 = 1073742092;
// pub const SDLK_AC_HOME: u32 = 1073742093;
// pub const SDLK_AC_BACK: u32 = 1073742094;
// pub const SDLK_AC_FORWARD: u32 = 1073742095;
// pub const SDLK_AC_STOP: u32 = 1073742096;
// pub const SDLK_AC_REFRESH: u32 = 1073742097;
// pub const SDLK_AC_BOOKMARKS: u32 = 1073742098;
// pub const SDLK_BRIGHTNESSDOWN: u32 = 1073742099;
// pub const SDLK_BRIGHTNESSUP: u32 = 1073742100;
// pub const SDLK_DISPLAYSWITCH: u32 = 1073742101;
// pub const SDLK_KBDILLUMTOGGLE: u32 = 1073742102;
// pub const SDLK_KBDILLUMDOWN: u32 = 1073742103;
// pub const SDLK_KBDILLUMUP: u32 = 1073742104;
// pub const SDLK_EJECT: u32 = 1073742105;
// pub const SDLK_SLEEP: u32 = 1073742106;
// pub const SDLK_APP1: u32 = 1073742107;
// pub const SDLK_APP2: u32 = 1073742108;
// pub const SDLK_AUDIOREWIND: u32 = 1073742109;
// pub const SDLK_AUDIOFASTFORWARD: u32 = 1073742110;
// pub const SDLK_SOFTLEFT: u32 = 1073742111;
// pub const SDLK_SOFTRIGHT: u32 = 1073742112;
// pub const SDLK_CALL: u32 = 1073742113;
// pub const SDLK_ENDCALL: u32 = 1073742114;

pub const sdlconsole_translateMatrix: [[u32; 2usize]; 95usize] = [
    [SDLK_ESCAPE, 0x01],
    [SDLK_1, 0x02],
    [SDLK_2, 0x03],
    [SDLK_3, 0x04],
    [SDLK_4, 0x05],
    [SDLK_5, 0x06],
    [SDLK_6, 0x07],
    [SDLK_7, 0x08],
    [SDLK_8, 0x09],
    [SDLK_9, 0x0A],
    [SDLK_0, 0x0B],
    [SDLK_MINUS, 0x0C],
    [SDLK_EQUALS, 0x0D],
    [SDLK_BACKSPACE, 0x0E],
    [SDLK_TAB, 0x0F],
    [SDLK_q, 0x10],
    [SDLK_w, 0x11],
    [SDLK_e, 0x12],
    [SDLK_r, 0x13],
    [SDLK_t, 0x14],
    [SDLK_y, 0x15],
    [SDLK_u, 0x16],
    [SDLK_i, 0x17],
    [SDLK_o, 0x18],
    [SDLK_p, 0x19],
    [SDLK_LEFTBRACKET, 0x1A],
    [SDLK_RIGHTBRACKET, 0x1B],
    [SDLK_RETURN, 0x1C],
    [SDLK_RETURN2, 0x1C],
    [SDLK_KP_ENTER, 0x1C],
    [SDLK_LCTRL, 0x1D],
    [SDLK_a, 0x1E],
    [SDLK_s, 0x1F],
    [SDLK_d, 0x20],
    [SDLK_f, 0x21],
    [SDLK_g, 0x22],
    [SDLK_h, 0x23],
    [SDLK_j, 0x24],
    [SDLK_k, 0x25],
    [SDLK_l, 0x26],
    [SDLK_SEMICOLON, 0x27],
    [SDLK_QUOTE, 0x28],
    [SDLK_BACKQUOTE, 0x29],
    [SDLK_LSHIFT, 0x2A],
    [SDLK_BACKSLASH, 0x2B],
    [SDLK_z, 0x2C],
    [SDLK_x, 0x2D],
    [SDLK_c, 0x2E],
    [SDLK_v, 0x2F],
    [SDLK_b, 0x30],
    [SDLK_n, 0x31],
    [SDLK_m, 0x32],
    [SDLK_COMMA, 0x33],
    [SDLK_PERIOD, 0x34],
    [SDLK_SLASH, 0x35],
    [SDLK_RSHIFT, 0x36],
    [SDLK_KP_MULTIPLY, 0x37],
    [SDLK_LALT, 0x38],
    [SDLK_SPACE, 0x39],
    [SDLK_CAPSLOCK, 0x3A],
    [SDLK_F1, 0x3B],
    [SDLK_F2, 0x3C],
    [SDLK_F3, 0x3D],
    [SDLK_F4, 0x3E],
    [SDLK_F5, 0x3F],
    [SDLK_F6, 0x40],
    [SDLK_F7, 0x41],
    [SDLK_F8, 0x42],
    [SDLK_F9, 0x43],
    [SDLK_F10, 0x44],
    [SDLK_NUMLOCKCLEAR, 0x45],
    [SDLK_SCROLLLOCK, 0x46],
    [SDLK_KP_7, 0x47],
    [SDLK_HOME, 0x47],
    [SDLK_KP_8, 0x48],
    [SDLK_UP, 0x48],
    [SDLK_KP_9, 0x49],
    [SDLK_PAGEUP, 0x49],
    [SDLK_KP_MINUS, 0x4A],
    [SDLK_KP_4, 0x4B],
    [SDLK_LEFT, 0x4B],
    [SDLK_KP_5, 0x4C],
    [SDLK_KP_6, 0x4D],
    [SDLK_RIGHT, 0x4D],
    [SDLK_KP_PLUS, 0x4E],
    [SDLK_KP_1, 0x4F],
    [SDLK_END, 0x4F],
    [SDLK_KP_2, 0x50],
    [SDLK_DOWN, 0x50],
    [SDLK_KP_3, 0x51],
    [SDLK_PAGEDOWN, 0x51],
    [SDLK_KP_0, 0x52],
    [SDLK_INSERT, 0x52],
    [SDLK_KP_PERIOD, 0x53],
    [SDLK_DELETE, 0x53],
];
