"""Generate uninitialized 16-bit OMF reservations for unrecovered TIM2 addresses."""
from struct import pack

# Segment IDs are indices into the FBOV table. Offsets are relative to the
# segment paragraph. Compile fragments under a common name to share one CS.
# BCC normally emits fixups in reverse order per OMF data record. TASM
# emits them in ascending order. These boundaries help identify modules.
SOURCES = {
    'anim': ('anim', 'animdraw', 'animread'),
    'mouse': ('mouse', 'mupdate', 'mkeys', 'mcursor'),
    'main': ('main', 'init', 'startup'),
    'input': ('input', 'redraw', 'frame'),
    'links': ('regions', 'links', 'damage', 'layers', 'bounds'),
    'render': ('preview', 'render', 'sprites', 'handles'),
    'interact': ('interact', 'joints', 'types', 'corners', 'nearby'),
    'manage': ('overlap', 'pick', 'edit', 'connect', 'lists', 'clone',
               'physics', 'tension', 'history', 'calendar'),
    'search': ('search', 'carry'),
    'sound': ('sound', 'playback', 'queue'),
}
# Keep the original module boundaries for the overlay manager. OVRDAT
# contributes memory descriptors only, immediately before OVRDATA.
OVERLAY_MEMBERS = {'OVRHALT', 'OVRHP', 'OVRMAN', 'OVRSWAP', 'OVRUSER',
                   'OVRDETEC', 'OVRDAT', 'OVRDATA'}

# CM.LIB uses source filenames in THEADR. Avoid colliding with the
# game's STRINGS.OBJ (33D1). All three members contribute to both
# _TEXT and _TEXTC, with their DATA following the rest of the runtime.
CM_MEMBERS = {'ctor2.cpp': 'CTOR2', 'ctor3.cpp': 'CTOR3', 'strings.cpp': 'CSTRINGS'}
STRING_SUPPORT = [
    ('ctor2', 0xf26a, 0xf2ba),
    ('ctor3', 0xf2ba, 0xf369),
    ('cstrings', 0xf369, 0xf532),
]

UNITS = {
    0: ('RUNTIME', [
        ('ovrhalt', 0x67bc, 0x67f0),
        ('ovrhp', 0x67f0, 0x67f1),
    ]),
    8: ('MAIN', [
        ('main', 0x19766, 0x1a00b),
        ('loop', 0x1a00b, 0x1a43e),
        ('table', 0x1a43e, 0x1a539),
        ('parts', 0x1a539, 0x1aa22),
    ]),
    9: ('FIELD', [
        ('input', 0x1aa22, 0x1b31b),
        ('links', 0x1b31b, 0x1cabd),
        ('render', 0x1cabd, 0x1e098),
        ('interact', 0x1e098, 0x1f66f),
        ('widget', 0x1f66f, 0x1f717),
    ]),
    10: ('SIM', [
        ('manage', 0x1f717, 0x24564),
        ('defaults', 0x24564, 0x2464c),
        ('search', 0x2464c, 0x24ed6),
    ]),
    11: ('AUDIO', [
        ('textfx', 0x24ed6, 0x24fcc),
        ('sound', 0x24fcc, 0x25c75),
        ('sndmem', 0x25c75, 0x26176),
        ('geometry', 0x26176, 0x265b9),
    ]),
    12: ('TRIG', [
        ('trigtab', 0x265ba, 0x279bc),
        ('trig', 0x279bc, 0x27ae4),
    ]),
    13: ('TURNS', [
        ('goalbar', 0x27ae4, 0x28450),
        ('head2hed', 0x28450, 0x28943),
    ]),
    14: ('BEHAVE', [
        ('type3', 0x28943, 0x2919b),
        ('type4', 0x2919b, 0x294e7),
        ('type5', 0x294e7, 0x2981c),
        ('type6', 0x2981c, 0x29a9c),
        ('type11', 0x29a9c, 0x29b99),
        ('type12', 0x29b99, 0x2a34b),
        ('type13', 0x2a34b, 0x2a665),
        ('type15', 0x2a665, 0x2a798),
        ('type16', 0x2a798, 0x2a9fc),
        ('type17', 0x2a9fc, 0x2aad8),
        ('type18', 0x2aad8, 0x2adf0),
        ('type19', 0x2adf0, 0x2afe3),
        ('type20', 0x2afe3, 0x2b162),
        ('type21', 0x2b162, 0x2b314),
        ('type22', 0x2b314, 0x2b49e),
        ('type23', 0x2b49e, 0x2b57a),
        ('type24', 0x2b57a, 0x2b7ab),
        ('type25', 0x2b7ab, 0x2b8a4),
        ('type26', 0x2b8a4, 0x2bac6),
        ('type27', 0x2bac6, 0x2bdff),
        ('type29', 0x2bdff, 0x2bf00),
        ('type30', 0x2bf00, 0x2c333),
        ('type31', 0x2c333, 0x2c768),
        ('type32', 0x2c768, 0x2c847),
        ('type33', 0x2c847, 0x2c997),
        ('type34', 0x2c997, 0x2c9f7),
        ('type35', 0x2c9f7, 0x2cca1),
        ('type36', 0x2cca1, 0x2cfff),
        ('type37', 0x2cfff, 0x2d8db),
        ('type38', 0x2d8db, 0x2db6b),
        ('type39', 0x2db6b, 0x2dc9b),
        ('type40', 0x2dc9b, 0x2ddcf),
        ('type41', 0x2ddcf, 0x2e2ed),
        ('type42', 0x2e2ed, 0x2e861),
        ('type45', 0x2e861, 0x2e9e3),
        ('type47', 0x2e9e3, 0x2ea9c),
        ('type50', 0x2ea9c, 0x2ec22),
        ('type51', 0x2ec22, 0x2f01f),
        ('type53', 0x2f01f, 0x2f1fd),
        ('type54', 0x2f1fd, 0x2f905),
        ('type55', 0x2f905, 0x2fa92),
        ('type57', 0x2fa92, 0x2fbc9),
        ('type59', 0x2fbc9, 0x2fc66),
        ('type58', 0x2fc66, 0x2fe1a),
        ('type61', 0x2fe1a, 0x30196),
        ('type62', 0x30196, 0x304d1),
        ('type64', 0x304d1, 0x305f4),
        ('type65', 0x305f4, 0x30674),
        ('type66', 0x30674, 0x30742),
        ('type67', 0x30742, 0x307c6),
        ('type69', 0x307c6, 0x308b7),
        ('type70', 0x308b7, 0x30d8b),
        ('type71', 0x30d8b, 0x30e0a),
        ('type72', 0x30e0a, 0x30f02),
        ('type73', 0x30f02, 0x310b7),
        ('type74', 0x310b7, 0x31252),
        ('type75', 0x31252, 0x315e9),
        ('type78', 0x315e9, 0x31732),
        ('type79', 0x31732, 0x31abd),
        ('type80', 0x31abd, 0x31d43),
        ('type81', 0x31d43, 0x3209e),
        ('type88', 0x3209e, 0x32233),
        ('type89', 0x32233, 0x3263b),
        ('type90', 0x3263b, 0x32890),
        ('type94', 0x32890, 0x3290d),
        ('type96', 0x3290d, 0x329b4),
        ('type97', 0x329b4, 0x32b81),
        ('type98', 0x32b81, 0x32c1a),
        ('type107', 0x32c1a, 0x32c6a),
        ('type108', 0x32c6a, 0x32e68),
        ('type109', 0x32e68, 0x33259),
        ('type116', 0x33259, 0x3354f),
        ('type117', 0x3354f, 0x33979),
        ('type119', 0x33979, 0x33a59),
        ('type120', 0x33a59, 0x33ac7),
        ('type127', 0x33ac7, 0x33b32),
        ('type136', 0x33b32, 0x33c88),
        ('type137', 0x33c88, 0x33fa1),
        ('type138', 0x33fa1, 0x34085),
        ('type148', 0x34085, 0x34197),
        ('type121', 0x34197, 0x342f9),
        ('effects', 0x342f9, 0x34d11),
    ]),
    16: ('BITMAP', [
        ('bitmap', 0x34d12, 0x3553a),
        ('bmpcache', 0x3553a, 0x358d8),
        ('bmpexp', 0x358d8, 0x35a3a),
        ('planar', 0x35a3a, 0x35bcd),
        ('bmptile', 0x35bcd, 0x35c65),
    ]),
    17: ('EMS', [
        ('ems', 0x35c70, 0x35df6),
        ('emsdrv', 0x35df6, 0x36160),
        ('emsheap', 0x36160, 0x363cc),
    ]),
    18: ('MOUSE', [
        ('shade', 0x363cc, 0x36558),
        ('mouse', 0x36558, 0x37b25),
        ('vgapixel', 0x37b25, 0x37d97),
        ('ilbm', 0x37d97, 0x38232),
        ('split', 0x38232, 0x3845b),
        ('crtc', 0x3845b, 0x384d1),
        ('snapshot', 0x384d1, 0x38736),
        ('border', 0x38736, 0x38ab7),
    ]),
    19: ('CONFIG', [
        ('chunk', 0x38ab7, 0x38cb6),
        ('config', 0x38cb6, 0x38f48),
        ('binio', 0x38f48, 0x39116),
    ]),
    20: ('STRINGS', [
        ('strtab', 0x39116, 0x3996a),
        ('font', 0x3996a, 0x39b2a),
        ('strings', 0x39b2a, 0x39eb5),
        ('stredit', 0x39eb5, 0x3a05d),
        ('textlay', 0x3a05d, 0x3adec),
        ('style', 0x3adec, 0x3b047),
        ('textdraw', 0x3b047, 0x3b233),
    ]),
    21: ('ANIM', [('anim', 0x3b233, 0x3be07)]),
    22: ('EVENT', [
        ('tags', 0x3be07, 0x3c945),
        ('widgets', 0x3c945, 0x3d3ec),
        ('actions', 0x3d3ec, 0x3d843),
        ('random', 0x3d843, 0x3d8eb),
        ('replay', 0x3d8eb, 0x3dad4),
        ('record', 0x3dad4, 0x3dcf1),
        ('stream', 0x3dcf1, 0x3e243),
        ('keymap', 0x3e243, 0x3e48a),
    ]),
    23: ('IFACE', [
        ('iface', 0x3e48a, 0x3eba1),
        ('buttons', 0x3eba1, 0x3edd8),
        ('editbox', 0x3edd8, 0x3fa7b),
        ('movewin', 0x3fa7b, 0x3fb0f),
        ('adjust', 0x3fb0f, 0x3fbfe),
    ]),
    24: ('FILES', [
        ('chdir', 0x3fbfe, 0x3fc6a),
        ('filelist', 0x3fc6a, 0x40044),
        ('getdir', 0x40044, 0x40083),
        ('remove', 0x40083, 0x400bb),
        ('rename', 0x400bb, 0x40112),
        ('drive', 0x40112, 0x4017f),
    ]),
    25: ('FRAMES', [
        ('vqt', 0x4017f, 0x404c0),
        ('vqtleaf', 0x404c0, 0x40705),
        ('vqtdraw', 0x40705, 0x407de),
        ('frload', 0x407de, 0x40c6e),
        ('vqtfile', 0x40c6e, 0x40eb6),
        ('vqtexp', 0x40eb6, 0x411ce),
        ('vqtfast', 0x411ce, 0x41a07),
    ]),
    26: ('DRIVER', [
        ('seq', 0x41a08, 0x43e03),
        ('patch', 0x43e03, 0x43ed8),
        ('drivers', 0x43ed8, 0x44030),
        ('voices', 0x44030, 0x441ac),
        ('drvchunk', 0x441ac, 0x44240),
        ('voice', 0x44240, 0x4430e),
        ('score', 0x4430e, 0x44896),
        ('sndblock', 0x44896, 0x44956),
        ('drvfx', 0x44956, 0x44ba8),
        ('dac', 0x44ba8, 0x44c16),
        ('drvfree', 0x44c16, 0x44ce3),
        ('release', 0x44ce3, 0x44e21),
        ('drvstop', 0x44e21, 0x44fc3),
        ('drvlevel', 0x44fc3, 0x45087),
        ('drvload', 0x45087, 0x4534b),
        ('drvplay', 0x4534b, 0x45620),
        ('drvstart', 0x45620, 0x456dc),
        ('drvend', 0x456dc, 0x45786),
        ('sndentry', 0x45786, 0x4596f),
        ('resize', 0x4596f, 0x459a1),
    ]),
    29: ('OVERLAY', [
        ('ovrman', 0x459a2, 0x46288),
        ('ovrswap', 0x46288, 0x466c4),
        ('ovruser', 0x466c4, 0x4671f),
        ('ovrdetec', 0x4671f, 0x46bf3),
        ('ovrdata', 0x46bf3, 0x46bf5),
    ]),
    30: ('STRING', [
        ('ctor2', 0x46bf5, 0x46cc3),
        ('ctor3', 0x46cc3, 0x46eb2),
        ('cstrings', 0x46eb2, 0x476a2),
    ]),
    31: ('CLASSES', [
        ('cursors', 0x476b0, 0x47780),
        ('classes', 0x47780, 0x477f0),
        ('fxstyle', 0x477f0, 0x47830),
        ('ovstate', 0x47830, 0x487f8),
    ]),
    32: ('BMPSTATE', [('bmpstate', 0x48800, 0x49810)]),
    33: ('MSTATE', [('mstate', 0x49810, 0x4988f)]),
    34: ('CHSTATE', [('chstate', 0x49890, 0x4989e)]),
    35: ('TSTATE', [
        ('tstate', 0x498a0, 0x49c90),
        ('defstyle', 0x49c90, 0x49cac),
    ]),
    36: ('ANIMSIZE', [('animsize', 0x49cb0, 0x49cbe)]),
    37: ('ESTATE', [('estate', 0x49cc0, 0x4a134)]),
    38: ('EDSTATE', [('edstate', 0x4a140, 0x4a15a)]),
    39: ('FSTATE', [('fstate', 0x4a160, 0x4a164)]),
}

OVERLAYS = {49: 'MOTION', 50: 'DIALOG', 51: 'TOOLTIP', 52: 'MENU',
            53: 'PARTBIN', 54: 'PANEL', 55: 'DOSREQ', 56: 'MUSICBOX', 57: 'SOLVED',
            58: 'GRAVITY', 59: 'INFO', 60: 'HELP', 61: 'PROGPART', 62: 'HTLOCK',
            63: 'PROFESOR', 64: 'SOLVE', 65: 'HINTBOX', 66: 'CAPTURE',
            67: 'PROGRESS', 68: 'PARTLOAD', 69: 'LEVEL', 70: 'TOOLS', 71: 'INTRO',
            72: 'BACKDROP', 73: 'SIGNIN', 74: 'LOADSAVE', 75: 'TOUR', 76: 'USERPREF',
            77: 'SYSRES', 78: 'CREDITS', 79: 'BINSOLVE', 80: 'PUZZDISP',
            81: 'SPLITVGA', 82: 'DEVICES'}


def overlay_objects(name):
    # Each source resets BCC's 1 KiB fixup blocks. TLINK combines objects
    # with the same code segment into a single stub and overlay payload.
    if name == 'DEVICES':
        return ('ROLLING', 'RECTVERT', 'WALLS', 'ANCHORS', 'PIPES', 'IGNITE', 'GEARS', 'LASERS')
    return (name,)


# Publics for missing modules only. New definitions must replace their labels.
CODE = {
    0: {'_open_resources': 0x2a3, '_load_cd_data': 0x3ef, '_close_resources': 0x566,
        '_locate_resource': 0x6d2, '_read_far': 0xde2, '_resource_eof': 0x1082,
        '_resource_setbuf': 0x1187, '_strcpy': 0x5472,
        '_copy_tag': 0x132f, '_init_dac': 0x1356, '_stop_dac': 0x1384,
        '_set_sample_rate': 0x135d, '_pump_stream': 0x1364, '_prepare_stream': 0x136f,
        '_prime_stream': 0x1376, '_play_stream': 0x137d, '_stop_stream': 0x138b,
        '_sample_position': 0x13a4, '_time': 0x217f,
        '_open_output': 0xb20, '_close_output': 0xc9d, '_resource_read': 0xd10,
        '_resource_seek': 0xe6d, '_resource_tell': 0xf2a, '_read_byte': 0xfdc,
        '_resource_write': 0x10d5, '_write_byte': 0x1135, '_game_malloc': 0x127a,
        '_game_calloc': 0x12bf, '_game_free': 0x130c, '__abort': 0x13f1, '_abort': 0x143a,
        '___ErrorMessage': 0x173e,
        '_chdir': 0x147f, '_setdisk': 0x18a4, '_mkdir': 0x1c7d, '_remove': 0x2036,
        '_findfirst': 0x3f20, '_findnext': 0x3f57, '__getdcwd': 0x4906, '_rename': 0x516a,
        '_exit': 0x17bf, '__exit': 0x17d2, 'F_LXMUL@': 0x180a, '_multiply_long': 0x180a, 'F_SCOPY@': 0x1842,
        '_getdate': 0x185e, 'F_LDIV@': 0x18f0, '_divide_long': 0x18f0, 'F_LXLSH@': 0x199e,
        'F_LUDIV@': 0x18f7, '_unsigned_divide_long': 0x18f7,
        '_shift_left_long': 0x199e, 'F_LXRSH@': 0x19bf, '_shift_right_long': 0x19bf,
        'F_LXURSH@': 0x19df, 'F_PADA@': 0x1a00, '__setupio': 0x20a2, '_tolower': 0x21ca, '_toupper': 0x21fa,
        '_compare_huge': 0x1821, 'F_PADD@': 0x1a88,
        '__ExceptInit': 0x2a3e, '_farmalloc': 0x2df5,
        '_atoi': 0x3bfb, '_fclose': 0x3d77, '_fgets': 0x3eac, '_fopen': 0x418e,
        '_fread': 0x4306, '_fseek': 0x43c4, '_ftell': 0x4431,
        '_fgetc': 0x4820, '_printf': 0x4d37,
        '_sprintf': 0x53c0, '_stricmp': 0x5494,
        '@$bdele$qpv': 0x1499, '@$bnew$qui': 0x1dd2, '___InitExceptBlock': 0x27ad,
        '_free': 0x3157, '_malloc': 0x3226, '_realloc': 0x337f,
        '_memcpy': 0x49eb, '_memset': 0x4a32, '_memmove': 0x4a97, '_strlen': 0x54d4,
        '@xalloc@raise$qv': 0x59e3, '@xmsg@$bctr$qrx6string': 0x5bc7,
        '@xmsg@$bctr$qrx4xmsg': 0x5c6b, '@xmsg@$bdtr$qv': 0x5ced,
        '@_ThrowException$qnvt1t1t1uiuiuipuc': 0x6d2e},
    1: {'_config_step': 0x6, '_change_language': 0x36b, '_list_languages': 0x49d},
    2: {'_cd_0001': 0x1, '_stop_cd': 0xe, '_cd_drive': 0x18, '_cd_play': 0x22,
        '_cd_pause': 0x106, '_cd_state': 0x11d, '_cd_015c': 0x15c, '_cd_busy': 0x2cb},
    4: {'_open_sound_stream': 0xc43, '_close_sound_stream': 0xea5, '_read_sound_stream': 0xf77,
        '_sound_stream_size': 0x1073, '_seek_sound_stream': 0x1097, '_stop_timer': 0x3f9a,
        '_setup_vga': 0x211c, '_capture_box': 0x538e, '_restore_box': 0x5dbe,
        '_copy_box': 0x48ea, '_present_page': 0x4d23, '_get_pixel': 0x5d5a,
        '_start_mouse': 0x5809, '_install_mouse': 0x58c2, '_poll_mouse': 0x5a10,
        '_move_mouse': 0x5a3a, '_mouse_button': 0x5a7c, '_read_key': 0x4cb1,
        '_key_pressed': 0x4cfa,
        '_load_palette': 0x2137, '_set_palette': 0x233c, '_free_palette': 0x23a8,
        '_video_25b7': 0x25b7, '_fill_box': 0x384e, '_install_tick': 0x3ec0,
        '_remove_tick': 0x3f0a, '_video_3f2d': 0x3f2d, '_video_48f6': 0x48f6, '_video_4e33': 0x4e33,
        '_video_4e8d': 0x4e8d, '_video_5196': 0x5196, '_draw_text': 0x51ad,
        '_pixel_bytes': 0x5392, '_alloc_pixels': 0x5396, '_free_pixels': 0x540f,
        '_video_line': 0x571c, '_far_fill': 0x5c3e, '_video_5cd2': 0x5cd2,
        '_open_video': 0x5dc2, '_stop_video': 0x5ef7, '_restore_video': 0x5f0c,
        '_use_font': 0x4d27, '_measure_text': 0x4e9e, '_measure_char': 0x531a,
        '_read_font': 0x6ebb, '_discard_font': 0x723a,
        '_put_pixel': 0x5d8c, '_save_bank': 0x6938, '_restore_bank': 0x6982,
        '_bank_size': 0x6e37, '_is_bank': 0x6ea1, '_read_headers': 0x7d94,
        '_read_legacy_frames': 0x7f52, '_set_frame_flag': 0x7553,
        '_release_frames': 0x8315, '_draw_packed': 0x395a, '_draw_scaled': 0x2114,
        '_draw_planar': 0x2110, '_tile_packed': 0x6106, '_tile_planar': 0x4164,
        '_read_legacy_screen': 0x7abe,
        '_open_bank': 0x69e3, '_find_chunk': 0x6a7f, '_close_bank': 0x6e6d},
    5: {'_init_memory': 0x4, '_allocate': 0x137, '_deallocate': 0x29c},
    6: {'_init_1358': 0x4, '_close_1358': 0x121,
        '_add_resource': 0x224, '_remove_resource': 0x450, '_find_resource': 0x598,
        '_resource_name': 0x739, '_resource_index': 0x847, '_resource_refs': 0xa00,
        '_lock_resource': 0x6bd, '_unlock_resource': 0x6f6, '_set_resource_data': 0x917,
        '_resource_data': 0x7d9, '_set_resource_index': 0x989,
        '_reclaim_memory': 0xadd},
    7: {'_toggle_event': 0xa, '_set_toggle': 0xb1},
}
DATA = {'_frame_scratch': 0x214, '_config_path': 0x2ac, '_temp_path': 0x2fc,
        '_idle_ticks': 0x49a,
        '_pick_background': 0x49c, '_level_state': 0x49e, '_speed_rating': 0x4a0,
        '__stklen': 0x4a2, '_bin_color': 0x4a4, '_outline_style': 0x4a6, '_line_color': 0x4a8,
        '_edit_cursor': 0x4aa, '_box_volume': 0x4ac, '_time_a': 0x4ae, '_time_b': 0x4b0, '_match_length': 0x4b2,
        '_mode': 0x4b4, '_bin_mode': 0x4b6, '_backdrop_active': 0x4b8,
        '_part_types': 0x4ba, '_level_number': 0x30d4,
        '_text_color': 0x4550, '_text_background': 0x4551, '_text_mode': 0x4552, '_port_enabled': 0x4553,
        '_port_left': 0x4554, '_port_right': 0x4556, '_port_top': 0x4558,
        '_port_bottom': 0x455a, '_fill_style': 0x455c, '_fill_color': 0x455d,
        '_pen_color': 0x455e, '_game_page': 0x4562, '_page_base': 0x4564, '_work_page': 0x4566,
        '_third_page': 0x4560, '_color_mask': 0x4571, '_timer_ready': 0x51b2,
        '_keyboard_ready': 0x5252, '_mouse_ready': 0x5824, '__argv': 0x612a,
        '_draw_page': 0x4568, '_video_mode': 0x456d, '_screen_width': 0x4c3a, '_screen_height': 0x4c3c,
        '_screen_rows': 0x4c42, '_solid_span': 0x502e, '_fast_pixel': 0x505e,
        '_frame_bytes': 0x503a, '_cursor_ticks': 0x51b3,
        '__nfile': 0x5ba4, '__heaplen': 0x5bd2}
BSS = {'_probing_cd': 0x64e2, '_disk_error': 0x64e4, '_cursor_frame': 0x66c2, '_cursor_wait': 0x66c4,
       '_path_buffer': 0x66c6, '_state_6716': 0x6716, '_pool_base': 0x6718,
       '_base_path': 0x671a, '_line_depth': 0x67a0, '_regions': 0x67a2,
       '_free_regions': 0x67a4, '_cleared_regions': 0x67a6, '_region_pool': 0x67a8,
       '_regions_changed': 0x67aa, '_last_handle': 0x67ac, '_handle_base': 0x67ae,
       '_handle_frame': 0x67c8, '_picked_part': 0x67e2, '_pick_filter': 0x67e6,
       '_cd_letter': 0x67e8, '_idle_exit': 0x67e9, '_credits_ticks': 0x67eb, '_timer_paused': 0x67ed,
       '_input_seen': 0x67ef, '_allow_builtin': 0x67f1, '_free_parts': 0x67f3,
       '_state_67f7': 0x67f7, '_compact_audio': 0x67f9,
       '_frame_number': 0x67fb, '_timer_67fd': 0x67fd, '_delay_ticks': 0x67ff,
       '_active_handle': 0x6801, '_handles_anm': 0x6803, '_skip_marks': 0x6805,
       '_holiday': 0x6807, '_handle_x': 0x6809, '_handle_y': 0x680b, '_field_top': 0x680d,
       '_field_bottom': 0x680f, '_field_left': 0x6811, '_field_right': 0x6813,
       '_render_flags': 0x6815, '_quit_requested': 0x6817, '_handles_bmp': 0x6819,
       '_mouse_hidden': 0x681b, '_game_palette': 0x681d, '_logo_palette': 0x6821,
       '_black_palette': 0x6825, '_small_font': 0x6829, '_system_font': 0x682b,
       '_clip_left': 0x682d, '_clip_right': 0x682f, '_clip_top': 0x6831,
       '_clip_bottom': 0x6833, '_full_left': 0x6835, '_full_right': 0x6837,
       '_full_top': 0x6839, '_full_bottom': 0x683b, '_line_start': 0x683d, '_line_end': 0x6841,
       '_head_a': 0x6845, '_tail_a': 0x6849, '_head_b': 0x684d, '_tail_b': 0x6851,
       '_head_c': 0x6855, '_tail_c': 0x6859, '_current_part': 0x685d, '_render_lists': 0x6861,
       '_handle_mask': 0x6885, '_level_name': 0x6887, '_level_goal': 0x68af, '_view_x': 0x6a3f,
       '_view_y': 0x6a41, '_air_density': 0x6a43, '_gravity': 0x6a45, '_saved_x': 0x6a47,
       '_saved_y': 0x6a49, '_sound_id': 0x6a4b, '_player_color': 0x6a4d,
       '_status_color': 0x6a4e, '_saved_level': 0x6a4f,
       '_saved_cursor': 0x6c17, '_part_mode': 0x6c19,
       '_origin_x': 0x6c1b, '_origin_y': 0x6c1d, '_grab_x': 0x6c1f, '_grab_y': 0x6c21,
       '_pending_frames': 0x6c23,
       '_valentines': 0x6c25, '_st_patricks': 0x6c27, '_halloween': 0x6c29,
       '_christmas': 0x6c2b, '_action': 0x6c2d, '_tool': 0x6c2f, '_drag_a': 0x6c31,
       '_drag_b': 0x6c35, '_drag_c': 0x6c39, '_round_index': 0x6c3d, '_score_a': 0x6c3f,
       '_score_b': 0x6c41, '_player': 0x6c45, '_timed_ticks': 0x6c47, '_timer_active': 0x6c49,
       '_name_a': 0x6c4b, '_name_b': 0x6c56, '_pool_active': 0x6c61, '_pool_free': 0x6c63,
       '_turn': 0x6c65, '_match_index': 0x6c67, '_part_frames': 0x6c69,
       '_part_anims': 0x6ca4, '_interface_count': 0x6ed6,
       '_music_id': 0x6ed8,
       '_secondary_id': 0x6eda, '_sample_id': 0x6edc, '_sample_priority': 0x6ede,
       '_bank': 0x6ee0, '_sound_ready': 0x6ee2, '_queued': 0x6ee4, '_bank_name': 0x6ee6,
       '_music_available': 0x6f36, '_samples_available': 0x6f38, '_paused': 0x6f3a,
       '_requests': 0x6f3e, '_loading_id': 0x6f8e, '_extra_buffer': 0x6f90,
       '_effect_buffer': 0x6f92, '_music_buffer': 0x6f96, '_blocks': 0x6f9a,
       '_free_blocks': 0x6f9e, '_channels': 0x6fa2, '_free_channels': 0x6fa6,
       '_special_buffer': 0x6faa, '_pools_ready': 0x6fae, '_music_owner': 0x6faf,
       '_effect_owner': 0x6fb1, '_editor': 0x6fb4, '_editing_goal': 0x7006,
       '_widget_group': 0x7008, '_level_dirty': 0x700a, '_edit_damage': 0x700c,
       '_bar_hidden': 0x701c, '_draft_a': 0x701e, '_draft_b': 0x7029, '_dialog_result': 0x7034,
       '_result_message': 0x7036, '_dialog_fonts': 0x7360, '_dialog_border': 0x736a,
       '_scroll_widget': 0x7370, '_scroll_lines': 0x7372,
       '_visible_lines': 0x7374, '_total_lines': 0x7376,
       '_tip_box': 0x7380, '_tip_sample': 0x7398, '_tip_ticks': 0x73b0,
       '_tip_refs': 0x73b2, '_tip_count': 0x73b4, '_tip_skip': 0x73b6,
       '_tip_font': 0x73b8, '_tip_bitmap': 0x73ba, '_tip_target': 0x73bc,
       '_tip_index': 0x73c0, '_tip_x': 0x73c2, '_tip_y': 0x73c6,
       '_tip_w': 0x73ca, '_tip_h': 0x73ce, '_tip_restore': 0x73d2,
       '_tip_pixels': 0x73d4, '_menu_result': 0x73dc, '_menu_description': 0x73de,
       '_icon_banks': 0x73e0, '_bin_count': 0x73f4, '_bin_group': 0x73f6,
       '_bin_space': 0x73f8, '_bin_page': 0x73fa, '_bin_height': 0x73fc,
       '_panel_height': 0x73fe, '_panel_group': 0x7400,
       '_file_shift': 0x7402, '_path_box': 0x7404, '_joined_path': 0x741c,
       '_dos_name': 0x747a, '_dos_title': 0x7487, '_file_action': 0x74a5,
       '_saving': 0x74a7, '_dos_list': 0x74a9, '_file_count': 0x74ad,
       '_rows_drawn': 0x74af, '_page_size': 0x74b1, '_file_font': 0x74b3,
       '_first_row': 0x74b5, '_file_index': 0x74b7, '_file_box': 0x74b9,
       '_row_top': 0x74d1, '_row_height': 0x74d3, '_list_width': 0x74d5,
       '_show_dirs': 0x74d7, '_browsing': 0x74d9, '_file_anim': 0x74db,
       '_new_dir': 0x74dd, '_file_result': 0x74e6, '_file_cancel': 0x74e8,
       '_sound_label': 0x74ea, '_music_done': 0x7502, '_track_index': 0x7504,
       '_last_track': 0x7506, '_track_id': 0x7508, '_effect_index': 0x750a,
       '_last_effect': 0x750c, '_effect_id': 0x750e, '_last_effect_id': 0x7510,
       '_track_count': 0x7512, '_effect_count': 0x7514, '_solved_result': 0x7516,
       '_slider_offset': 0x7518, '_gravity_done': 0x751a,
       '_new_gravity': 0x751c, '_new_density': 0x751e,
       '_info_step': 0x7520, '_info_title': 0x7522, '_description_index': 0x7540,
       '_info_done': 0x7542, '_info_anim': 0x7544, '_info_x': 0x7546,
       '_info_y': 0x7548, '_info_frame': 0x754a, '_info_wait': 0x754c,
       '_help_step': 0x754e, '_help_name': 0x7550, '_help_text': 0x756e,
       '_help_done_x': 0x780c, '_help_pick_x': 0x780e, '_help_voice': 0x7810,
       '_choice_offset': 0x7812, '_choice_result': 0x7814, '_choice_index': 0x7816,
       '_choice_valid': 0x7818, '_choice_frame': 0x781a, '_choice_start': 0x781c,
       '_choice_count': 0x781e, '_choice_anim': 0x7820, '_mass_step': 0x7822,
       '_bounce_step': 0x7824, '_density_step': 0x7826, '_friction_step': 0x7828,
       '_shot_count': 0x782a, '_frame_step': 0x782c, '_choice_type': 0x782e,
       '_choice_part': 0x7830, '_choice_font': 0x7834, '_choice_color': 0x7836,
       '_choice_char': 0x7838, '_htlock_group': 0x783a,
       '_voice_path': 0x783c, '_professor_refs': 0x7850, '_speech_frame': 0x7852,
       '_mouth_frame': 0x7854, '_idle_frame': 0x7856, '_idle_choice': 0x7858,
       '_speech_anim': 0x785a, '_idle_anim': 0x785c, '_voice_step': 0x785e,
       '_voice_id': 0x7860, '_voice_chain': 0x7862, '_voice_playing': 0x7864,
       '_voice_ticks': 0x7866, '_voice_cues': 0x786a, '_next_cue': 0x786e,
       '_voice_delay': 0x7872, '_voice_file': 0x7874, '_voice_start': 0x7876,
       '_voice_length': 0x787a,
       '_solve_box': 0x787e, '_goals_enabled': 0x7896, '_goals': 0x7898,
       '_goal_delay': 0x7928, '_solve_result': 0x792a, '_delay_text': 0x792c,
       '_first_text': 0x7931, '_last_text': 0x7935, '_count_text': 0x7939,
       '_area_x': 0x793c, '_area_y': 0x7941, '_area_w': 0x7946, '_area_h': 0x794b,
       '_preview_anim': 0x7950, '_extra_anim': 0x7952, '_goal_anim': 0x7954,
       '_preview_x': 0x7956, '_preview_y': 0x7958, '_preview_frame': 0x795a,
       '_preview_wait': 0x795c, '_preview_end': 0x795e, '_goal_end': 0x7960,
       '_extra_end': 0x7962, '_goal_start': 0x7964, '_goal_part': 0x7966,
       '_option_count': 0x796a, '_goal_option': 0x796c, '_use_delay': 0x796e,
       '_use_count': 0x7970, '_use_none': 0x7972, '_use_above': 0x7974,
       '_use_below': 0x7976, '_use_gone': 0x7978, '_use_area': 0x797a,
       '_use_frame': 0x797c, '_preview_override': 0x797e,
       '_hint_text': 0x7980, '_active_hint': 0x7a7f,
       '_puzzle_file': 0x7a84, '_candidate_path': 0x7a91, '_default_save': 0x7ae1,
       '_saved_name': 0x7b31, '_progress_path': 0x7b45,
       '_level_path': 0x7b96, '_level_magic': 0x7bf4, '_level_version': 0x7bf6,
       '_bad_part_type': 0x7bf8, '_part_index': 0x7bfa, '_part_table': 0x7bfc,
       '_rope_end': 0x7c00, '_resize_origin': 0x7c04, '_resize_size': 0x7c08,
       '_backdrop_widget': 0x7c0c,
       '_signin_path': 0x7c10, '_signin_name': 0x7c60, '_signin_control': 0x7c74,
       '_signin_files': 0x7c76, '_signin_count': 0x7c7a, '_signin_rows': 0x7c7c,
       '_signin_capacity': 0x7c7e, '_signin_first': 0x7c80, '_signin_index': 0x7c82,
       '_signin_box': 0x7c84, '_signin_top': 0x7c9c, '_signin_height': 0x7c9e,
       '_signin_done': 0x7ca0, '_loadsave_result': 0x7ca2,
       '_tour_result': 0x7ca4, '_tour_path': 0x7ca6,
       '_original_language': 0x7cf6, '_current_language': 0x7cf8,
       '_no_goal_text': 0x7cfa, '_save_header': 0x7cfc, '_guest_name': 0x7cfe,
       '_exit_text': 0x7d00, '_memory_error': 0x7d02, '_memory_available': 0x7d04,
       '_memory_required': 0x7d06, '_easy_start_disk': 0x7d08, '_easy_start_setup': 0x7d0a,
       '_quit_prompt': 0x7d0c, '_system_buffer': 0x7d0e,
       '_credits_done': 0x7d10, '_credits_scroll': 0x7d12,
       '_bin_message': 0x7d14, '_bin_solved_done': 0x7e12,
       '_puzzle_box': 0x7e14, '_puzzle_label': 0x7e2c, '_puzzle_title_done': 0x7e40,
       '_drawing_laser': 0x7e42, '_laser_frames': 0x7e44,
       '_mixer_frames': 0x7e4e, '_mixer_end': 0x7e8e,
       '_behavior_state': 0x7e90, '_effect_left': 0x8002,
       '_effect_right': 0x8004, '_effect_top': 0x8006, '_effect_bottom': 0x8008,
       '_bitmap_error': 0x800a, '_bitmap_needed': 0x8014, '_split_rows': 0x8018, '_capture': 0x801a,
       '_caret_limit': 0x801e, '_bitmap_limit': 0x8020, '_expand_in_ems': 0x8022, '_local_heap': 0x8024,
       '_local_block': 0x8028, '_saved_ems_page': 0x802c, '_saved_ems_available': 0x8030,
       '_saved_ems_version': 0x8031, '_saved_no_ems': 0x8032,
       '_cursor_priority': 0x8034, '_raw_x': 0x8036, '_raw_y': 0x8038,
       '_polling_buttons': 0x803a, '_painting_cursor': 0x803c, '_saved_port': 0x803e,
       '_saved_left': 0x8040, '_saved_right': 0x8042, '_saved_top': 0x8044, '_saved_bottom': 0x8046,
       '_saved_work': 0x8048, '_saved_draw': 0x804a, '_cursor_x': 0x804c, '_cursor_y': 0x804e,
       '_key_motion': 0x805c, '_active_font': 0x8076, '_anim_retry': 0x8078,
       '_mouse_x': 0x8050, '_mouse_y': 0x8052, '_pointer_x': 0x8054,
       '_pointer_y': 0x8056, '_buttons': 0x8058, '_other_buttons': 0x805a, '_key_code': 0x805e,
       '_scan_code': 0x8060, '_key_down': 0x8062, '_modifiers': 0x8064,
       '_mouse_visible': 0x8066, '_restrict_mouse': 0x8068, '_two_player': 0x806a,
       '_input_active': 0x806c, '_modal_a': 0x806e, '_modal_b': 0x8072,
       '_tag_buffer': 0x807a, '_short_count': 0x80cb, '_long_count': 0x80cd,
       '_tag_groups': 0x80cf, '_short_tags': 0x80d3, '_long_tags': 0x80d7,
       '_group_count': 0x80db, '_front_widget': 0x80de, '_back_widget': 0x80e2,
       '_current_widget': 0x80e6, '_widget_removed': 0x80ea, '_widgets_added': 0x80ec,
       '_focus_id': 0x80ee, '_replay_name': 0x80f0, '_replay_state': 0x8140,
       '_replay_file': 0x8150, '_record_name': 0x8152, '_record_state': 0x81a2,
       '_record_file': 0x81b2, '_first_record': 0x81b4, '_stream_ticks': 0x81b6,
       '_streaming': 0x81ba, '_stream_id': 0x81bb, '_stream_size': 0x81bd,
       '_stream_priority': 0x81bf, '_stream_timer': 0x81c1, '_keymap': 0x81c4,
       '_key_sequence': 0x81c8, '_key_length': 0x81d2, '_interface_version': 0x81d4,
       '_reverse_y': 0x8d12, '_reverse_x': 0x8d14, '_index_bits': 0x8d18,
       '_vqt_palette': 0x8d1a, '_vqt_busy': 0x8d1c, '_vqt_input': 0x8d1e,
       '_vqt_flip': 0x8d26, '_vqt_stream': 0x8d28, '_next_color': 0x8d2a,
       '_flipped_block': 0x8d2c, '_draw_zero': 0x8d2e, '_effect_voices': 0x8d30,
       '_driver_ticks': 0x8d4c, '_current_sound_entry': 0x8d4e, '_entry_filter': 0x8d52}


def segment_name(index):
    name, _ = UNITS.get(index, (f'SEG{index}', []))
    return {0: '_TEXT', 29: '_OVRTEXT_', 30: '_TEXTC', 39: '_FARDATA'}.get(index, name + '_TEXT')


def record(tag, body):
    block = pack('<BH', tag, len(body)+1) + body
    return block + bytes([-sum(block) & 255])


def counted(text):
    return bytes([len(text)]) + text.encode('ascii')


DGROUP_CLASSES = {'DATA', 'BSS', 'INITDATA', 'EXITDATA'}
# Public OMF segment attributes. Alignment applies to each contribution,
# so only the leading definition should introduce padding.
BYTE, WORD, PARAGRAPH = 0x28, 0x48, 0x68
CODE_ALIGNMENT = {16: WORD, 17: PARAGRAPH, 26: WORD, 27: WORD}


def reserve(path, specs, alignment=None):
    """Emit SEGDEFs and PUBDEFs, with no executable or data payload."""
    out = bytearray(record(0x80, counted(path.stem)))
    names = ['', 'DGROUP']
    for name, cls, size, symbols in specs:
        for label in (name, cls):
            if label not in names:
                names.append(label)
    out += record(0x96, b''.join(map(counted, names)))
    group = bytearray([2])
    for i, (name, cls, size, symbols) in enumerate(specs, 1):
        if not 0 <= size <= 65535:
            raise ValueError(f'Bad reservation {name}: {size}')
        if cls in DGROUP_CLASSES:
            attr = WORD
            group.extend([255, i])
        elif cls == 'OVRINFO':
            attr = PARAGRAPH
        else:
            attr = alignment.get(name, BYTE) if alignment else BYTE
        out += record(0x98, pack('<BHBBB', attr, size, names.index(name)+1,
                                 names.index(cls)+1, 1))
    if len(group) > 1:
        out += record(0x9a, group)
    for i, (_, cls, _, symbols) in enumerate(specs, 1):
        for name, offset in symbols.items():
            out += record(0x90, bytes([int(cls in DGROUP_CLASSES), i]) +
                          counted(name) + pack('<HB', offset, 0))
    path.write_bytes(out + record(0x8a, b'\0'))


def relative(labels, origin):
    return {key: value-origin for key, value in labels.items()}


def generate(work, image):
    # TLINK creates one FBOV row per segment, including empty ones.
    # Declare the resident segments before C0M so that _FARDATA, its
    # last far data slot, follows the other eight far state segments.
    order = [(segment_name(i), 'CODE' if i < 31 else 'FAR_DATA', 0, {})
             for i in range(40)]
    alignment = {segment_name(i): value for i, value in CODE_ALIGNMENT.items()}
    alignment['TRIG_TEXT'] = WORD
    alignment.update({segment_name(i): PARAGRAPH for i in range(31, 40)})
    reserve(work / 'ORDER.OBJ', order, alignment)
    # C0M defines the first 0x2a3 bytes of _TEXT and 0xa2 bytes of _DATA.
    objects = ['ORDER', 'C0M', 'PREFIX']
    specs = []

    def flush():
        name = f'PAD{len(objects)}'
        reserve(work / (name + '.OBJ'), specs)
        objects.append(name)
        specs.clear()

    if list(OVERLAYS) != list(image.overlays):
        raise ValueError('Overlay modules must cover the full FBOV directory in order')
    for i in range(40):
        seg = image.segments[i]
        pos = seg.base + seg.start if i else 0x2a3
        units = UNITS.get(i, (None, []))[1]
        segment = segment_name(i)
        cls = {0: 'FAR_DATA', 1: 'CODE'}[seg.flags]
        # A recovered table may have unresolved symbols on either side.
        labels = CODE.get(i, {})
        for obj, first, last in units:
            before = {k: v for k, v in labels.items() if seg.base + v < first - image.header}
            if first != image.header + pos or before:
                specs.append((segment, cls, first-image.header-pos,
                              relative(before, pos-seg.base)))
            if obj == 'ctor2':
                # __OvrSize ends at DS:5A36. CSTRINGS supplies the last
                # 102 bytes of _DATA, including three range error messages.
                specs.append(('_DATA', 'DATA', 0x6138-0x5a36, {'___xalloc': 0x5c3a-0x5a36}))
            if obj == 'ovrman':
                # Declare OVRINFO segments in load order before the first
                # library module. TLINK appends _EXEINFO_ with the directory.
                for part in ('_OVRDATA_', '_STUB_', '_EXTSEG_', '_EMSSEG_', '_VDISKSEG_'):
                    specs.append((part, 'OVRINFO', 0, {}))
            if obj == 'vqt':
                # Reserve the graphics globals before the VQT callbacks.
                specs.append(('_DATA', 'DATA', 0x58f8-0x42a0, {}))
            if obj == 'vqtfile':
                # Two zero bytes separate BMP:SCL: and SCR:VQT:.
                specs.append(('_DATA', 'DATA', 0x593a-0x5938, {}))
            if obj == 'type3':
                # The overlay data runs from DS:31E6 through DS:3C71.
                # Link the code objects in resident stub order.
                objects.extend(['DLGDATA', 'TIPDATA'])
                for name in OVERLAYS.values():
                    objects.extend(f'/o {obj} /o-' for obj in overlay_objects(name))
            if obj == 'sound':
                # Sound defaults and ID tables occupy DS:30D6..318B.
                specs.append(('_DATA', 'DATA', 0x30d6-0x49a, {}))
            if obj == 'input':
                # Last turn and the simulation constants precede the TIM string.
                objects.append('RUNSTATE')
            if specs:
                flush()
            if obj == 'ovrdata':
                objects.append('OVRDAT')  # extended and expanded memory state
            objects.append(obj.upper())
            pos = last-image.header
            labels = {k: v for k, v in labels.items() if k not in before}
        # Leave space for the exception helpers in the three _TEXTC
        # objects. Their _TEXT contributions arrive together at index 30.
        end = STRING_SUPPORT[0][1] - image.header if i == 0 else seg.base + seg.end
        if pos != end or labels:
            specs.append((segment, cls, end-pos, relative(labels, pos-seg.base)))
        if i == 30:
            tail = image.segments[0].end - (STRING_SUPPORT[-1][2] - image.header)
            specs.append(('_TEXT', 'CODE', tail, {}))
    # MAIN starts at DS:034C with the overlay buffer override.
    reserve(work / 'PREFIX.OBJ', [
        ('_DATA', 'DATA', 0x34c-0xa2, relative(DATA, 0xa2)),
        ('_BSS', 'BSS', 0x906c-0x61e2, relative(BSS, 0x61e2)),
    ])
    # OVRUSER supplies the first startup and shutdown callbacks.
    specs.append(('_INIT_', 'INITDATA', 0x30-6, {}))
    specs.append(('_EXIT_', 'EXITDATA', 0xc-6, {}))
    # Keep the final two runtime tables distinct for the FBOV directory.
    specs.append(('_CVTSEG', 'DATA', 2, {}))
    specs.append(('_SCNSEG', 'DATA', 6, {}))
    flush()
    return objects
