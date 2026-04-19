#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]

use core::ffi::c_uint;

// pub const SDLK_UNKNOWN: c_uint = 0;
pub const SDLK_RETURN: c_uint = 13;
pub const SDLK_ESCAPE: c_uint = 27;
pub const SDLK_BACKSPACE: c_uint = 8;
pub const SDLK_TAB: c_uint = 9;
pub const SDLK_SPACE: c_uint = 32;
// pub const SDLK_EXCLAIM: c_uint = 33;
// pub const SDLK_QUOTEDBL: c_uint = 34;
// pub const SDLK_HASH: c_uint = 35;
// pub const SDLK_PERCENT: c_uint = 37;
// pub const SDLK_DOLLAR: c_uint = 36;
// pub const SDLK_AMPERSAND: c_uint = 38;
pub const SDLK_QUOTE: c_uint = 39;
// pub const SDLK_LEFTPAREN: c_uint = 40;
// pub const SDLK_RIGHTPAREN: c_uint = 41;
// pub const SDLK_ASTERISK: c_uint = 42;
// pub const SDLK_PLUS: c_uint = 43;
pub const SDLK_COMMA: c_uint = 44;
pub const SDLK_MINUS: c_uint = 45;
pub const SDLK_PERIOD: c_uint = 46;
pub const SDLK_SLASH: c_uint = 47;
pub const SDLK_0: c_uint = 48;
pub const SDLK_1: c_uint = 49;
pub const SDLK_2: c_uint = 50;
pub const SDLK_3: c_uint = 51;
pub const SDLK_4: c_uint = 52;
pub const SDLK_5: c_uint = 53;
pub const SDLK_6: c_uint = 54;
pub const SDLK_7: c_uint = 55;
pub const SDLK_8: c_uint = 56;
pub const SDLK_9: c_uint = 57;
// pub const SDLK_COLON: c_uint = 58;
pub const SDLK_SEMICOLON: c_uint = 59;
// pub const SDLK_LESS: c_uint = 60;
pub const SDLK_EQUALS: c_uint = 61;
// pub const SDLK_GREATER: c_uint = 62;
// pub const SDLK_QUESTION: c_uint = 63;
// pub const SDLK_AT: c_uint = 64;
pub const SDLK_LEFTBRACKET: c_uint = 91;
pub const SDLK_BACKSLASH: c_uint = 92;
pub const SDLK_RIGHTBRACKET: c_uint = 93;
// pub const SDLK_CARET: c_uint = 94;
// pub const SDLK_UNDERSCORE: c_uint = 95;
pub const SDLK_BACKQUOTE: c_uint = 96;
pub const SDLK_a: c_uint = 97;
pub const SDLK_b: c_uint = 98;
pub const SDLK_c: c_uint = 99;
pub const SDLK_d: c_uint = 100;
pub const SDLK_e: c_uint = 101;
pub const SDLK_f: c_uint = 102;
pub const SDLK_g: c_uint = 103;
pub const SDLK_h: c_uint = 104;
pub const SDLK_i: c_uint = 105;
pub const SDLK_j: c_uint = 106;
pub const SDLK_k: c_uint = 107;
pub const SDLK_l: c_uint = 108;
pub const SDLK_m: c_uint = 109;
pub const SDLK_n: c_uint = 110;
pub const SDLK_o: c_uint = 111;
pub const SDLK_p: c_uint = 112;
pub const SDLK_q: c_uint = 113;
pub const SDLK_r: c_uint = 114;
pub const SDLK_s: c_uint = 115;
pub const SDLK_t: c_uint = 116;
pub const SDLK_u: c_uint = 117;
pub const SDLK_v: c_uint = 118;
pub const SDLK_w: c_uint = 119;
pub const SDLK_x: c_uint = 120;
pub const SDLK_y: c_uint = 121;
pub const SDLK_z: c_uint = 122;
pub const SDLK_CAPSLOCK: c_uint = 1073741881;
pub const SDLK_F1: c_uint = 1073741882;
pub const SDLK_F2: c_uint = 1073741883;
pub const SDLK_F3: c_uint = 1073741884;
pub const SDLK_F4: c_uint = 1073741885;
pub const SDLK_F5: c_uint = 1073741886;
pub const SDLK_F6: c_uint = 1073741887;
pub const SDLK_F7: c_uint = 1073741888;
pub const SDLK_F8: c_uint = 1073741889;
pub const SDLK_F9: c_uint = 1073741890;
pub const SDLK_F10: c_uint = 1073741891;
pub const SDLK_F11: c_uint = 1073741892;
pub const SDLK_F12: c_uint = 1073741893;
// pub const SDLK_PRINTSCREEN: c_uint = 1073741894;
pub const SDLK_SCROLLLOCK: c_uint = 1073741895;
// pub const SDLK_PAUSE: c_uint = 1073741896;
pub const SDLK_INSERT: c_uint = 1073741897;
pub const SDLK_HOME: c_uint = 1073741898;
pub const SDLK_PAGEUP: c_uint = 1073741899;
pub const SDLK_DELETE: c_uint = 127;
pub const SDLK_END: c_uint = 1073741901;
pub const SDLK_PAGEDOWN: c_uint = 1073741902;
pub const SDLK_RIGHT: c_uint = 1073741903;
pub const SDLK_LEFT: c_uint = 1073741904;
pub const SDLK_DOWN: c_uint = 1073741905;
pub const SDLK_UP: c_uint = 1073741906;
pub const SDLK_NUMLOCKCLEAR: c_uint = 1073741907;
// pub const SDLK_KP_DIVIDE: c_uint = 1073741908;
pub const SDLK_KP_MULTIPLY: c_uint = 1073741909;
pub const SDLK_KP_MINUS: c_uint = 1073741910;
pub const SDLK_KP_PLUS: c_uint = 1073741911;
pub const SDLK_KP_ENTER: c_uint = 1073741912;
pub const SDLK_KP_1: c_uint = 1073741913;
pub const SDLK_KP_2: c_uint = 1073741914;
pub const SDLK_KP_3: c_uint = 1073741915;
pub const SDLK_KP_4: c_uint = 1073741916;
pub const SDLK_KP_5: c_uint = 1073741917;
pub const SDLK_KP_6: c_uint = 1073741918;
pub const SDLK_KP_7: c_uint = 1073741919;
pub const SDLK_KP_8: c_uint = 1073741920;
pub const SDLK_KP_9: c_uint = 1073741921;
pub const SDLK_KP_0: c_uint = 1073741922;
pub const SDLK_KP_PERIOD: c_uint = 1073741923;
// pub const SDLK_APPLICATION: c_uint = 1073741925;
// pub const SDLK_POWER: c_uint = 1073741926;
// pub const SDLK_KP_EQUALS: c_uint = 1073741927;
// pub const SDLK_F13: c_uint = 1073741928;
// pub const SDLK_F14: c_uint = 1073741929;
// pub const SDLK_F15: c_uint = 1073741930;
// pub const SDLK_F16: c_uint = 1073741931;
// pub const SDLK_F17: c_uint = 1073741932;
// pub const SDLK_F18: c_uint = 1073741933;
// pub const SDLK_F19: c_uint = 1073741934;
// pub const SDLK_F20: c_uint = 1073741935;
// pub const SDLK_F21: c_uint = 1073741936;
// pub const SDLK_F22: c_uint = 1073741937;
// pub const SDLK_F23: c_uint = 1073741938;
// pub const SDLK_F24: c_uint = 1073741939;
// pub const SDLK_EXECUTE: c_uint = 1073741940;
// pub const SDLK_HELP: c_uint = 1073741941;
// pub const SDLK_MENU: c_uint = 1073741942;
// pub const SDLK_SELECT: c_uint = 1073741943;
// pub const SDLK_STOP: c_uint = 1073741944;
// pub const SDLK_AGAIN: c_uint = 1073741945;
// pub const SDLK_UNDO: c_uint = 1073741946;
// pub const SDLK_CUT: c_uint = 1073741947;
// pub const SDLK_COPY: c_uint = 1073741948;
// pub const SDLK_PASTE: c_uint = 1073741949;
// pub const SDLK_FIND: c_uint = 1073741950;
// pub const SDLK_MUTE: c_uint = 1073741951;
// pub const SDLK_VOLUMEUP: c_uint = 1073741952;
// pub const SDLK_VOLUMEDOWN: c_uint = 1073741953;
// pub const SDLK_KP_COMMA: c_uint = 1073741957;
// pub const SDLK_KP_EQUALSAS400: c_uint = 1073741958;
// pub const SDLK_ALTERASE: c_uint = 1073741977;
// pub const SDLK_SYSREQ: c_uint = 1073741978;
// pub const SDLK_CANCEL: c_uint = 1073741979;
// pub const SDLK_CLEAR: c_uint = 1073741980;
// pub const SDLK_PRIOR: c_uint = 1073741981;
pub const SDLK_RETURN2: c_uint = 1073741982;
// pub const SDLK_SEPARATOR: c_uint = 1073741983;
// pub const SDLK_OUT: c_uint = 1073741984;
// pub const SDLK_OPER: c_uint = 1073741985;
// pub const SDLK_CLEARAGAIN: c_uint = 1073741986;
// pub const SDLK_CRSEL: c_uint = 1073741987;
// pub const SDLK_EXSEL: c_uint = 1073741988;
// pub const SDLK_KP_00: c_uint = 1073742000;
// pub const SDLK_KP_000: c_uint = 1073742001;
// pub const SDLK_THOUSANDSSEPARATOR: c_uint = 1073742002;
// pub const SDLK_DECIMALSEPARATOR: c_uint = 1073742003;
// pub const SDLK_CURRENCYUNIT: c_uint = 1073742004;
// pub const SDLK_CURRENCYSUBUNIT: c_uint = 1073742005;
// pub const SDLK_KP_LEFTPAREN: c_uint = 1073742006;
// pub const SDLK_KP_RIGHTPAREN: c_uint = 1073742007;
// pub const SDLK_KP_LEFTBRACE: c_uint = 1073742008;
// pub const SDLK_KP_RIGHTBRACE: c_uint = 1073742009;
// pub const SDLK_KP_TAB: c_uint = 1073742010;
// pub const SDLK_KP_BACKSPACE: c_uint = 1073742011;
// pub const SDLK_KP_A: c_uint = 1073742012;
// pub const SDLK_KP_B: c_uint = 1073742013;
// pub const SDLK_KP_C: c_uint = 1073742014;
// pub const SDLK_KP_D: c_uint = 1073742015;
// pub const SDLK_KP_E: c_uint = 1073742016;
// pub const SDLK_KP_F: c_uint = 1073742017;
// pub const SDLK_KP_XOR: c_uint = 1073742018;
// pub const SDLK_KP_POWER: c_uint = 1073742019;
// pub const SDLK_KP_PERCENT: c_uint = 1073742020;
// pub const SDLK_KP_LESS: c_uint = 1073742021;
// pub const SDLK_KP_GREATER: c_uint = 1073742022;
// pub const SDLK_KP_AMPERSAND: c_uint = 1073742023;
// pub const SDLK_KP_DBLAMPERSAND: c_uint = 1073742024;
// pub const SDLK_KP_VERTICALBAR: c_uint = 1073742025;
// pub const SDLK_KP_DBLVERTICALBAR: c_uint = 1073742026;
// pub const SDLK_KP_COLON: c_uint = 1073742027;
// pub const SDLK_KP_HASH: c_uint = 1073742028;
// pub const SDLK_KP_SPACE: c_uint = 1073742029;
// pub const SDLK_KP_AT: c_uint = 1073742030;
// pub const SDLK_KP_EXCLAM: c_uint = 1073742031;
// pub const SDLK_KP_MEMSTORE: c_uint = 1073742032;
// pub const SDLK_KP_MEMRECALL: c_uint = 1073742033;
// pub const SDLK_KP_MEMCLEAR: c_uint = 1073742034;
// pub const SDLK_KP_MEMADD: c_uint = 1073742035;
// pub const SDLK_KP_MEMSUBTRACT: c_uint = 1073742036;
// pub const SDLK_KP_MEMMULTIPLY: c_uint = 1073742037;
// pub const SDLK_KP_MEMDIVIDE: c_uint = 1073742038;
// pub const SDLK_KP_PLUSMINUS: c_uint = 1073742039;
// pub const SDLK_KP_CLEAR: c_uint = 1073742040;
// pub const SDLK_KP_CLEARENTRY: c_uint = 1073742041;
// pub const SDLK_KP_BINARY: c_uint = 1073742042;
// pub const SDLK_KP_OCTAL: c_uint = 1073742043;
// pub const SDLK_KP_DECIMAL: c_uint = 1073742044;
// pub const SDLK_KP_HEXADECIMAL: c_uint = 1073742045;
pub const SDLK_LCTRL: c_uint = 1073742048;
pub const SDLK_LSHIFT: c_uint = 1073742049;
pub const SDLK_LALT: c_uint = 1073742050;
// pub const SDLK_LGUI: c_uint = 1073742051;
// pub const SDLK_RCTRL: c_uint = 1073742052;
pub const SDLK_RSHIFT: c_uint = 1073742053;
// pub const SDLK_RALT: c_uint = 1073742054;
// pub const SDLK_RGUI: c_uint = 1073742055;
// pub const SDLK_MODE: c_uint = 1073742081;
// pub const SDLK_AUDIONEXT: c_uint = 1073742082;
// pub const SDLK_AUDIOPREV: c_uint = 1073742083;
// pub const SDLK_AUDIOSTOP: c_uint = 1073742084;
// pub const SDLK_AUDIOPLAY: c_uint = 1073742085;
// pub const SDLK_AUDIOMUTE: c_uint = 1073742086;
// pub const SDLK_MEDIASELECT: c_uint = 1073742087;
// pub const SDLK_WWW: c_uint = 1073742088;
// pub const SDLK_MAIL: c_uint = 1073742089;
// pub const SDLK_CALCULATOR: c_uint = 1073742090;
// pub const SDLK_COMPUTER: c_uint = 1073742091;
// pub const SDLK_AC_SEARCH: c_uint = 1073742092;
// pub const SDLK_AC_HOME: c_uint = 1073742093;
// pub const SDLK_AC_BACK: c_uint = 1073742094;
// pub const SDLK_AC_FORWARD: c_uint = 1073742095;
// pub const SDLK_AC_STOP: c_uint = 1073742096;
// pub const SDLK_AC_REFRESH: c_uint = 1073742097;
// pub const SDLK_AC_BOOKMARKS: c_uint = 1073742098;
// pub const SDLK_BRIGHTNESSDOWN: c_uint = 1073742099;
// pub const SDLK_BRIGHTNESSUP: c_uint = 1073742100;
// pub const SDLK_DISPLAYSWITCH: c_uint = 1073742101;
// pub const SDLK_KBDILLUMTOGGLE: c_uint = 1073742102;
// pub const SDLK_KBDILLUMDOWN: c_uint = 1073742103;
// pub const SDLK_KBDILLUMUP: c_uint = 1073742104;
// pub const SDLK_EJECT: c_uint = 1073742105;
// pub const SDLK_SLEEP: c_uint = 1073742106;
// pub const SDLK_APP1: c_uint = 1073742107;
// pub const SDLK_APP2: c_uint = 1073742108;
// pub const SDLK_AUDIOREWIND: c_uint = 1073742109;
// pub const SDLK_AUDIOFASTFORWARD: c_uint = 1073742110;
// pub const SDLK_SOFTLEFT: c_uint = 1073742111;
// pub const SDLK_SOFTRIGHT: c_uint = 1073742112;
// pub const SDLK_CALL: c_uint = 1073742113;
// pub const SDLK_ENDCALL: c_uint = 1073742114;

#[unsafe(no_mangle)]
pub static mut sdlconsole_translateMatrix: [[c_uint; 2usize]; 95usize] = [
	[ SDLK_ESCAPE, 0x01 ],
	[ SDLK_1, 0x02 ],
	[ SDLK_2, 0x03 ],
	[ SDLK_3, 0x04 ],
	[ SDLK_4, 0x05 ],
	[ SDLK_5, 0x06 ],
	[ SDLK_6, 0x07 ],
	[ SDLK_7, 0x08 ],
	[ SDLK_8, 0x09 ],
	[ SDLK_9, 0x0A ],
	[ SDLK_0, 0x0B ],
	[ SDLK_MINUS, 0x0C ],
	[ SDLK_EQUALS, 0x0D ],
	[ SDLK_BACKSPACE, 0x0E ],
	[ SDLK_TAB, 0x0F ],
	[ SDLK_q, 0x10 ],
	[ SDLK_w, 0x11 ],
	[ SDLK_e, 0x12 ],
	[ SDLK_r, 0x13 ],
	[ SDLK_t, 0x14 ],
	[ SDLK_y, 0x15 ],
	[ SDLK_u, 0x16 ],
	[ SDLK_i, 0x17 ],
	[ SDLK_o, 0x18 ],
	[ SDLK_p, 0x19 ],
	[ SDLK_LEFTBRACKET, 0x1A ],
	[ SDLK_RIGHTBRACKET, 0x1B ],
	[ SDLK_RETURN, 0x1C ],
	[ SDLK_RETURN2, 0x1C ],
	[ SDLK_KP_ENTER, 0x1C ],
	[ SDLK_LCTRL, 0x1D ],
	[ SDLK_a, 0x1E ],
	[ SDLK_s, 0x1F ],
	[ SDLK_d, 0x20 ],
	[ SDLK_f, 0x21 ],
	[ SDLK_g, 0x22 ],
	[ SDLK_h, 0x23 ],
	[ SDLK_j, 0x24 ],
	[ SDLK_k, 0x25 ],
	[ SDLK_l, 0x26 ],
	[ SDLK_SEMICOLON, 0x27 ],
	[ SDLK_QUOTE, 0x28 ],
	[ SDLK_BACKQUOTE, 0x29 ],
	[ SDLK_LSHIFT, 0x2A ],
	[ SDLK_BACKSLASH, 0x2B ],
	[ SDLK_z, 0x2C ],
	[ SDLK_x, 0x2D ],
	[ SDLK_c, 0x2E ],
	[ SDLK_v, 0x2F ],
	[ SDLK_b, 0x30 ],
	[ SDLK_n, 0x31 ],
	[ SDLK_m, 0x32 ],
	[ SDLK_COMMA, 0x33 ],
	[ SDLK_PERIOD, 0x34 ],
	[ SDLK_SLASH, 0x35 ],
	[ SDLK_RSHIFT, 0x36 ],
	[ SDLK_KP_MULTIPLY, 0x37 ],
	[ SDLK_LALT, 0x38 ],
	[ SDLK_SPACE, 0x39 ],
	[ SDLK_CAPSLOCK, 0x3A ],
	[ SDLK_F1, 0x3B ],
	[ SDLK_F2, 0x3C ],
	[ SDLK_F3, 0x3D ],
	[ SDLK_F4, 0x3E ],
	[ SDLK_F5, 0x3F ],
	[ SDLK_F6, 0x40 ],
	[ SDLK_F7, 0x41 ],
	[ SDLK_F8, 0x42 ],
	[ SDLK_F9, 0x43 ],
	[ SDLK_F10, 0x44 ],
	[ SDLK_NUMLOCKCLEAR, 0x45 ],
	[ SDLK_SCROLLLOCK, 0x46 ],
	[ SDLK_KP_7, 0x47 ],
	[ SDLK_HOME, 0x47 ],
	[ SDLK_KP_8, 0x48 ],
	[ SDLK_UP, 0x48 ],
	[ SDLK_KP_9, 0x49 ],
	[ SDLK_PAGEUP, 0x49 ],
	[ SDLK_KP_MINUS, 0x4A ],
	[ SDLK_KP_4, 0x4B ],
	[ SDLK_LEFT, 0x4B ],
	[ SDLK_KP_5, 0x4C ],
	[ SDLK_KP_6, 0x4D ],
	[ SDLK_RIGHT, 0x4D ],
	[ SDLK_KP_PLUS, 0x4E ],
	[ SDLK_KP_1, 0x4F ],
	[ SDLK_END, 0x4F ],
	[ SDLK_KP_2, 0x50 ],
	[ SDLK_DOWN, 0x50 ],
	[ SDLK_KP_3, 0x51 ],
	[ SDLK_PAGEDOWN, 0x51 ],
	[ SDLK_KP_0, 0x52 ],
	[ SDLK_INSERT, 0x52 ],
	[ SDLK_KP_PERIOD, 0x53 ],
	[ SDLK_DELETE, 0x53 ]
];