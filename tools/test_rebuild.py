"""Regression checks for the installed target and the partial link verifier."""
import re
from struct import pack, pack_into, unpack_from
import unittest

from layout import CM_CODE, CODE, OVERLAYS, UNITS
from rebuild import check_ordered_range, check_overlay, check_relocation_order, check_segment, compare
from tim2 import DGROUP_PARTS, Image, ROOT, fbov_directory, relocation_records, word
from trigtab import arctangent, cosine


class LayoutTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.image = Image()

    def test_directory(self):
        image = self.image
        self.assertEqual((image.header, image.fbov), (0x5400, 0x54240))
        self.assertEqual(len(image.relocs), 4206)
        self.assertEqual(len(image.segments), 94)
        self.assertEqual(len(image.overlays), 34)
        self.assertEqual(sum(len(o.entries) for o in image.overlays.values()), 311)
        self.assertEqual(sum(len(o.fixups) for o in image.overlays.values()), 3070)

    def test_entry_points(self):
        image = self.image
        calls = {site: image.destination(seg, off) for site, seg, off in image.calls()}
        self.assertEqual(calls[0x5547], 0x19766)
        self.assertEqual(calls[0x197e6], 0x6ae20)
        self.assertEqual(calls[0x197ef], 0x6b069)
        self.assertEqual(calls[0x197f8], 0x6c9d0)
        self.assertEqual(calls[0x6ae28], 0x0fd36)
        with self.assertRaises(ValueError):
            image.destination(0x45a0, 0x21)

    def test_complete_segments(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        for index, bounds, expected in [
            (0, (0, 0, 0xa1f6), (41462, 118)),
            (1, (0x0a1f, 6, 0x641), (1595, 82)),
            (2, (0x0a83, 1, 0x2f5), (756, 10)),
            (3, (0x0ab2, 5, 0x2b6), (689, 0)),
            (4, (0x0add, 6, 0x8404), (33790, 118)),
            (7, (0x1426, 10, 0x106), (252, 1)),
            (8, (0x1436, 6, 0x12c2), (4796, 182)),
            (9, (0x1562, 2, 0x4cf7), (19701, 181)),
            (10, (0x1a31, 7, 0x57c6), (22463, 78)),
            (11, (0x1fad, 6, 0x16e9), (5859, 100)),
            (12, (0x211b, 10, 0x1534), (5418, 0)),
            (13, (0x226e, 4, 0xe63), (3679, 99)),
            (14, (0x2354, 3, 0xc3d1), (50126, 708)),
            (16, (0x2f91, 2, 0xf55), (3923, 106)),
            (17, (0x3087, 0, 0x75c), (1884, 3)),
            (18, (0x30fc, 0xc, 0x26f7), (9963, 308)),
            (19, (0x336b, 7, 0x666), (1631, 50)),
            (20, (0x33d1, 6, 0x2123), (8477, 130)),
            (21, (0x35e3, 3, 0xbd7), (3028, 68)),
            (22, (0x36a0, 7, 0x268a), (9859, 108)),
            (23, (0x3908, 10, 0x177e), (6004, 133)),
            (24, (0x3a7f, 0xe, 0x58f), (1409, 42)),
            (25, (0x3ad7, 0xf, 0x1897), (6280, 63)),
            (26, (0x3c60, 8, 0x3fa1), (16281, 85)),
            (29, (0x405a, 2, 0x1255), (4691, 29)),
            (30, (0x417f, 5, 0xab2), (2733, 75)),
            (31, (0x422b, 0, 0x1148), (4424, 20)),
            (32, (0x4340, 0, 0x1010), (4112, 0)),
            (33, (0x4441, 0, 0x7f), (127, 0)),
            (34, (0x4449, 0, 0xe), (14, 0)),
            (35, (0x444a, 0, 0x40c), (1036, 6)),
            (36, (0x448b, 0, 0xe), (14, 0)),
            (37, (0x448c, 0, 0x474), (1140, 0)),
            (38, (0x44d4, 0, 0x1a), (26, 0)),
            (39, (0x44d6, 0, 4), (4, 0)),
        ]:
            with self.subTest(index=index):
                seg = self.image.segments[index]
                self.assertEqual((seg.paragraph, seg.start, seg.end), bounds)
                self.assertNotIn(index, CODE)
                cursor = self.image.header + seg.base + seg.start
                units = UNITS[index][1]
                if index == 0:
                    units = units + [CM_CODE]
                for _, first, last in units:
                    self.assertEqual(first, cursor)
                    cursor = last
                self.assertEqual(cursor, self.image.header + seg.base + seg.end)
                self.assertEqual(check_segment(self.image, linked, index), expected)

    def map_entries(self, index):
        # TLINK lists each public twice, by name and by address.
        seg = self.image.segments[index]
        symbols = (ROOT / 'build' / 'PARTIAL.MAP').read_text(encoding='cp437')
        return {int(off, 16): name for off, name in
                re.findall(f'{seg.paragraph:04X}:' + r'([0-9A-F]{4}) +(?:idle +)?_(\w+)', symbols)}

    def check_function_map(self, index, count, data=()):
        seg = self.image.segments[index]
        entries = self.map_entries(index)
        for offset, name in data:
            self.assertEqual(entries.pop(offset), name)
        # Every function here has the Borland push bp / mov bp,sp prologue.
        start = self.image.header + seg.base
        code = self.image.data[start:start + seg.end]
        prologues = {m.start() for m in re.finditer(b'\x55\x8b\xec', code)}
        self.assertEqual(len(entries), count)
        self.assertEqual(entries.keys(), prologues)
        return entries

    def test_resource_and_audio_entries(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        entries = {off: name for off, name in self.map_entries(0).items()
                   if 0x2a3 <= off < 0x13bc}
        self.assertEqual(entries, {
            0x2a3: 'OPEN_RESOURCES', 0x3ef: 'LOAD_CD_DATA', 0x566: 'CLOSE_RESOURCES',
            0x5e0: 'RESET_VOLUME', 0x5f4: 'RESOURCE_KEY', 0x6d2: 'LOCATE_RESOURCE',
            0x7db: 'FIND_ENTRY', 0x9ba: 'SELECT_VOLUME', 0xa7c: 'SEEK_VOLUME',
            0xabd: 'LOOKUP_FILE', 0xb20: 'OPEN_OUTPUT', 0xc9d: 'CLOSE_OUTPUT',
            0xd10: 'RESOURCE_READ', 0xde2: 'READ_FAR', 0xe6d: 'RESOURCE_SEEK',
            0xf2a: 'RESOURCE_TELL', 0xf67: 'RESOURCE_START', 0xf97: 'VOLUME_NAME',
            0xfc7: 'RESOURCE_REWIND', 0xfdc: 'READ_BYTE', 0x1082: 'RESOURCE_EOF',
            0x10d5: 'RESOURCE_WRITE', 0x1135: 'WRITE_BYTE', 0x1187: 'RESOURCE_SETBUF',
            0x11c2: 'RESOURCE_ERROR', 0x120b: 'OPEN_DESCRIPTOR', 0x121e: 'CREATE_DESCRIPTOR',
            0x1234: 'CLOSE_DESCRIPTOR', 0x1244: 'SEEK_DESCRIPTOR', 0x125d: 'READ_DESCRIPTOR',
            0x127a: 'GAME_MALLOC', 0x12bf: 'GAME_CALLOC', 0x130c: 'GAME_FREE',
            0x131c: 'APPEND_TAG', 0x132f: 'COPY_TAG', 0x1342: 'FIND_TAG_CHAR',
            0x1356: 'INIT_DAC', 0x135d: 'SET_SAMPLE_RATE', 0x1364: 'PUMP_STREAM',
            0x136f: 'PREPARE_STREAM', 0x1376: 'PRIME_STREAM', 0x137d: 'PLAY_STREAM',
            0x1384: 'STOP_DAC', 0x138b: 'STOP_STREAM', 0x13a4: 'SAMPLE_POSITION',
        })
        self.assertEqual([off for off, para in relocation_records(linked)
                          if para == 0 and 0x2a3 <= off < 0x13bc],
                         [0x58d, 0x4f2, 0x42b, 0x365, 0x2d0, 0x11cc])
        # All eight command wrappers pass the original argument list via SS:SI.
        base = word(linked, 8) * 16
        for off, command in [(0x1356, 0), (0x135d, 6), (0x1368, 1), (0x136f, 9),
                             (0x1376, 10), (0x137d, 11), (0x1384, 2), (0x138b, 12)]:
            self.assertEqual(linked[base+off:base+off+7],
                             pack('<BHBHB', 0xb8, command, 0xe8, 0x1392 - off - 6, 0xcb))

    def test_language_selection(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        self.assertEqual(self.check_function_map(1, 4), {
            6: 'CONFIG_STEP', 0x1f0: 'SAVE_LANGUAGE', 0x36b: 'CHANGE_LANGUAGE',
            0x49d: 'LIST_LANGUAGES',
        })
        # find_config loads messages early, init_game applies the language later.
        main = base + self.image.segments[8].base
        for site, early in [(0x89e, 1), (0x327, 0)]:
            self.assertEqual(unpack_from('<BBBHH', linked, main+site),
                             (0x6a, early, 0x9a, 6, 0x0a1f))
        code = base + self.image.segments[1].base
        hotspots = [off for off, para in relocation_records(linked)
                    if para == 0x0a1f and word(linked, code+off) == 0x422b]
        self.assertEqual(hotspots, [0x46a, 0x44e, 0x424])
        symbols = self.map_entries(83)
        self.assertEqual([symbols[p] for p in (0xa2, 0xaf, 0xff, 0x61e2)],
                         ['RESOURCE_ARCHIVE', 'RESOURCE_NEW', 'LANGUAGE_MARKER',
                          'LANGUAGE_ARCHIVE'])
        ds = base + self.image.segments[83].base
        self.assertEqual(linked[ds+0xa2:ds+0x10a],
                         b'RESOURCE.001\0' + b'RESOURCE.NEW'.ljust(80, b'\0') + b'SYSTEM.RES\0')
        self.assertEqual(linked[ds+0x199:ds+0x1b2], b'*.DAT\0LANGUAGE.RES\0wt\0rb\0')

    def test_cd_audio(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        self.assertEqual(self.check_function_map(2, 8), {
            1: 'INIT_CD', 0x0e: 'STOP_CD', 0x18: 'CD_DRIVE', 0x22: 'CD_PLAY',
            0x106: 'CD_PAUSE', 0x11d: 'CD_STATE', 0x15c: 'UPDATE_CD', 0x2cb: 'CD_BUSY',
        })
        symbols = self.map_entries(83)
        ds = base + self.image.segments[83].base
        self.assertEqual(symbols[0x1b2], 'CD_TRACKS')
        self.assertEqual(symbols[0x212], 'CD_MODE')
        self.assertEqual(word(linked, ds+0x212), 1)
        pairs = [unpack_from('<HH', linked, ds+p) for p in range(0x1b2, 0x212, 4)]
        self.assertEqual(pairs[-1], (0, 0))
        self.assertEqual([track for _, track in pairs[:19]], list(range(2, 21)))
        self.assertEqual(pairs[19:-1], [(1008, 12), (1009, 17), (1010, 7), (1023, 15)])
        self.assertEqual([symbols[p] for p in range(0x61f0, 0x61fa, 2)],
                         ['CD_CURRENT', 'CD_AVAILABLE', 'CD_REQUESTED', 'CD_SUSPENDED', 'CD_TRACK'])

    def test_mscdex(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        driver = base + self.image.segments[3].base
        self.assertEqual(self.map_entries(3), {
            0x3a: 'MSCDEX_DRIVE', 0x63: 'TRACK_START', 0xd6: 'TRACK_LENGTH',
            0x10f: 'MSCDEX_PLAY', 0x190: 'MSCDEX_STOP', 0x1ab: 'MSCDEX_PLAYING',
            0x232: 'AUDIO_POSITION', 0x23a: 'HEAD_POSITION', 0x279: 'RESTART_TRACK',
        })
        # The drive and track numbers are initially invalid. The two
        # IOCTL input buffers precede the first instruction in CS.
        self.assertEqual(linked[driver+5:driver+0x3a],
                         bytes([255])*6 + bytes(34) + bytes([11]) + bytes(6) + bytes([1]) + bytes(5))
        targets = [word(linked, base+16*para+off-2) for off, para in relocation_records(linked)
                   if para == 0x0a83 and word(linked, base+16*para+off) == 0x0ab2]
        self.assertEqual(targets, [0x1ab, 0x1ab, 0x190, 0x10f, 0x3a, 0x190, 0x3a])
        self.assertEqual(linked[driver+0x29b:driver+0x2a0], bytes.fromhex('b81015 cd2f'))

    def test_stream_methods(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(self.map_entries(83)[0x218], 'STREAM_METHODS')
        # These are near offsets in VIDEO_TEXT even though the descriptors
        # themselves reside in DGROUP. Only method zero has a write callback.
        entries = self.map_entries(4)
        for index, (workspace, decode, encode, init) in enumerate([
            (0, 'COPY_STREAM_BYTES', 'FLUSH_RAW', None),
            (0, 'UNPACK_RUNS', None, None),
            (0x3ab3, 'DECODE_LZW', None, 'INIT_LZW'),
            (0x2163, 'DECOMPRESS_LZH', None, 'INIT_LZH_READER'),
        ]):
            row = unpack_from('<7H', linked, ds+0x218+14*index)
            self.assertEqual(row[:3], (128, workspace, 0))
            self.assertEqual([entries[off] if off else None for off in row[3:]],
                             [decode, encode, None, init])
        self.assertEqual([entries[off] for off in (0xc43, 0xea5, 0xf77, 0x1073, 0x1097)],
                         ['OPEN_SOUND_STREAM', 'CLOSE_SOUND_STREAM', 'READ_SOUND_STREAM',
                          'SOUND_STREAM_SIZE', 'SEEK_SOUND_STREAM'])

    def test_video_dispatch(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        cs = base + self.image.segments[4].base
        ds = base + self.image.segments[83].base
        entries = self.map_entries(4)
        self.assertEqual(entries[0x2136], 'VIDEO_NOOP')
        self.assertEqual(linked[ds+0x5006:ds+0x50d2], pack('<HH', 0x2136, 0x0add)*51)
        self.assertEqual(unpack_from('<HH', linked, ds+0x51ae), (0x395e, 0x0add))
        self.assertEqual(entries[0x395e], 'DRAW_PACKED_RUNS')
        self.assertEqual(unpack_from('<13H', linked, cs+0x749c),
                         (0x7361,) + (0x737c,)*7 + (0x7340, 0x734b, 0x7356, 0x736a, 0x7373))
        # The scan converter jumps backwards from the return address by
        # seven bytes per row. Check both the base operand and all 400 steps.
        self.assertEqual(word(linked, cs+0x2d50), 0x384d)
        self.assertEqual(linked[cs+0x2d5d:cs+0x384d], bytes.fromhex('ab 03f9 03eb 13c6')*400)
        self.assertEqual(linked[cs+0x384d], 0xc3)

    def test_driver_interrupts(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        cs = word(linked, 8) * 16 + self.image.segments[4].base
        # Handler offsets in the timer, keyboard, BIOS tick and mouse setup.
        for site, handler in [(0x3f88, 0x3fd3), (0x4925, 0x49f9),
                              (0x4939, 0x4c03), (0x585e, 0x58d3)]:
            self.assertEqual(unpack_from('<BH', linked, cs+site), (0xba, handler))
        self.assertEqual([(off, word(linked, cs+off)) for off, para in relocation_records(linked)
                          if para == 0x0add and word(linked, cs+off)], [
            (0x3fdd, 0x45d5), (0x4929, 0x0add), (0x493d, 0x0add), (0x4a06, 0x45d5),
            (0x4bf1, 0x1436), (0x4c0d, 0x45d5), (0x4ffe, 0x0add), (0x58dd, 0x45d5)])

    def test_field_functions(self):
        entries = self.check_function_map(9, 74)
        for offset, name in [
            (0x0002, 'POLL_INPUT'), (0x03bb, 'PRESENT_FRAME'),
            (0x0503, 'DRAW_FIELD'), (0x0767, 'FINISH_FRAME'),
            (0x08fb, 'INIT_REGIONS'), (0x0949, 'CLOSE_REGIONS'),
            (0x0994, 'MARK_CONNECTIONS'), (0x1013, 'MARK_PART'),
            (0x209d, 'DRAW_PREVIEW'), (0x3678, 'UPDATE_JOINTS'),
        ]:
            self.assertEqual(entries[offset], name)

    def test_simulation_functions(self):
        entries = self.check_function_map(10, 78)
        # Direct references from the two preceding complete segments.
        calls = {off for site, seg, off in self.image.calls()
                 if 0x19766 <= site < 0x1f717 and seg == 0x1a31}
        self.assertEqual(len(calls), 14)
        self.assertTrue(calls <= entries.keys())
        for offset, name in [
            (0x0007, 'PART_ANGLE'), (0x0dda, 'PICK_PART'),
            (0x2106, 'UPDATE_ROPE'), (0x2a58, 'INSERT_PART'),
            (0x2f17, 'COPY_PART'), (0x33c6, 'SIZE_PART'),
            (0x366f, 'VERTEX_ANGLES'), (0x3cce, 'CONSTRAIN_ROPE'),
            (0x482a, 'SAVE_FRAME_HISTORY'), (0x4a0a, 'RESTORE_MACHINE'),
            (0x4e54, 'DEFAULT_COLLIDE'), (0x4f3c, 'FIND_NEIGHBORS'),
            (0x56ff, 'MOVE_CONTENTS'),
        ]:
            self.assertEqual(entries[offset], name)

    def test_sound_and_geometry_functions(self):
        entries = self.check_function_map(11, 28)
        calls = {off for _, seg, off in self.image.calls() if seg == 0x1fad}
        self.assertEqual(len(calls), 20)
        self.assertTrue(calls <= entries.keys())
        for offset, name in [
            (0x0006, 'INIT_TEXT_STYLES'), (0x00fc, 'OPEN_SOUND'),
            (0x01de, 'STOP_SOUND'), (0x02b4, 'LOAD_SOUND'),
            (0x0464, 'PLAY_SOUND'), (0x075d, 'SOUND_ENABLED'),
            (0x0997, 'ENQUEUE_SOUND'), (0x0ac9, 'PROCESS_SOUNDS'),
            (0x0d66, 'SOUND_PRIORITY'), (0x0da5, 'INIT_SOUND_POOLS'),
            (0x0fa8, 'ALLOC_SOUND'), (0x11b4, 'FREE_SOUND'),
            (0x12a6, 'ROTATE_VECTOR'), (0x1342, 'VECTOR_ANGLE'),
            (0x1463, 'BETWEEN'), (0x149f, 'INTERSECT_EDGES'),
            (0x16b0, 'ADJUST_EDGE'),
        ]:
            self.assertEqual(entries[offset], name)

        # The draw callbacks are the only nonzero fields. register_style
        # fills the missing methods when the game starts.
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        styles = word(linked, 8) * 16 + self.image.segments[31].base
        for offset, name in [(0x140, 'DRAW_SHADOW'), (0x15c, 'DRAW_HIGHLIGHT')]:
            ptr = styles + offset
            self.assertEqual(word(linked, ptr+2), 0x1fad)
            self.assertEqual(entries[word(linked, ptr)], name)
            self.assertEqual(linked[ptr+4:ptr+28], bytes(24))

    def test_sound_data(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        ranges = [('sound data', 0x4e226, 0x4e2dc)]
        compare(self.image, linked, ranges)
        # DS:318A points to the default cache list at DS:3180.
        ptr = word(linked, 8) * 16 + 0x4e2da - self.image.header
        self.assertEqual(word(linked, ptr), 0x3180)
        linked[ptr] ^= 1
        with self.assertRaisesRegex(ValueError, 'sound data at 0x4e2da'):
            compare(self.image, linked, ranges)

    def test_trig_symbols(self):
        # The tables are in CS. Three routines use SP without a BP frame.
        self.assertEqual(self.map_entries(12), {
            0x000a: 'COS_TABLE', 0x100c: 'ATAN_TABLE',
            0x140c: 'TRIG_X', 0x1434: 'TRIG_Y', 0x1459: 'ANGLE16',
            0x151c: 'ATAN_LOOKUP', 0x152b: 'SIGNED_PRODUCT',
        })
        calls = [off for _, seg, off in self.image.calls() if seg == 0x211b]
        self.assertEqual(len(calls), 40)
        self.assertEqual(set(calls), {0x140c, 0x1434, 0x151c, 0x152b})

    def test_trig_tables(self):
        # Check the generator against the installed tables independently
        # of the last partial link, including the negative cosine samples.
        for start, count, function in [(0x265ba, 2049, cosine), (0x275bc, 512, arctangent)]:
            with self.subTest(table=function.__name__):
                words = pack(f'<{count}h', *(function(i) for i in range(count)))
                self.assertEqual(words, self.image.data[start:start + 2 * count])

    def test_trig_relocation(self):
        # CS-relative table references should leave no DOS fixups.
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        pack_into('<HH', linked, word(linked, 24), 0x100c, 0x211b)
        with self.assertRaisesRegex(ValueError, '211B: relocation differs'):
            check_segment(self.image, linked, 12)

    def test_turn_functions(self):
        entries = self.check_function_map(13, 14)
        self.assertEqual(entries, {
            0x0004: 'INIT_GOAL_BAR', 0x00d8: 'CLOSE_GOAL_BAR',
            0x00f8: 'DRAW_GOAL_WIDGET', 0x01b4: 'UPDATE_DIGIT',
            0x0240: 'UPDATE_SCOREBOARD', 0x02ba: 'SET_PLAYER_BANNER',
            0x02f6: 'REFRESH_TURN_CLOCK', 0x0336: 'EDIT_GOAL',
            0x074c: 'PAINT_GOAL_BAR', 0x0970: 'SETUP_MATCH',
            0x0b24: 'MATCH_EVENT', 0x0ca4: 'SETUP_DIGIT',
            0x0d2b: 'REFRESH_SETUP', 0x0dbf: 'SHOW_MATCH_RESULT',
        })
        calls = [off for _, seg, off in self.image.calls() if seg == 0x226e]
        self.assertEqual(len(calls), 30)
        self.assertTrue(set(calls) <= entries.keys())

    def test_turn_data(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        ranges = [('turn data', 0x4e2dc, 0x4e336)]
        compare(self.image, linked, ranges)
        # DS:31A6 holds the initialized settings before setup_match runs.
        start = word(linked, 8) * 16 + 0x4e2f6 - self.image.header
        self.assertEqual(linked[start:start+6], pack('<3H', 5, 2700, 2700))
        linked[start] ^= 1
        with self.assertRaisesRegex(ValueError, 'turn data at 0x4e2f6'):
            compare(self.image, linked, ranges)

    def test_behavior_functions(self):
        entries = self.check_function_map(14, 290)
        calls = [off for _, seg, off in self.image.calls() if seg == 0x2354]
        self.assertEqual(len(calls), 7)
        self.assertEqual({entries[off] for off in calls}, {
            'BOUNDS_TYPE_6', 'BOUNDS_TYPE_12', 'BOUNDS_TYPE_42', 'RELEASE_70',
            'HELPER_A8C9', 'TURN_TYPE_54', 'ACTIVATE_74',
        })
        self.assertEqual(entries[0xba3e], 'APPLY_EFFECT')

        # Follow the original near pointers at DS:04BA to the eight far
        # callback slots in each PartType. Some types share descriptors.
        image = self.image
        ds = 0x4b150
        roles = ('COLLIDE', 'UPDATE', 'RESET', 'FLIP', 'RESIZE', 'PULL', 'DRAW', 'CREATE')
        types, slots, targets = set(), set(), set()
        references = 0
        for part in range(281):
            desc = ds + word(image.data, ds + 0x4ba + part * 2)
            for i, role in enumerate(roles):
                slot = desc + 4*i
                if word(image.data, slot + 2) != 0x2354:
                    continue
                self.assertIn(slot + 2 - image.header, image.relocs)
                off = word(image.data, slot)
                self.assertEqual(entries[off].split('_')[0], role)
                types.add(part)
                slots.add(slot)
                targets.add(off)
                references += 1
        self.assertEqual((len(types), references, len(slots), len(targets)), (91, 276, 268, 256))

    def test_behavior_data(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        ranges = [('part data', 0x4edc2, 0x4f138)]
        compare(self.image, linked, ranges)
        # Type 117 has eight orientations spaced by 1/8 turn at DS:3F76.
        start = word(linked, 8) * 16 + 0x4f0c6 - self.image.header
        self.assertEqual(linked[start:start+16], pack('<8H', *range(0, 65536, 8192)))
        linked[start] ^= 1
        with self.assertRaisesRegex(ValueError, 'part data at 0x4f0c6'):
            compare(self.image, linked, ranges)

    def test_bitmap_functions(self):
        # Index 15 shares the paragraph but has no code.
        empty = self.image.segments[15]
        self.assertEqual((empty.paragraph, empty.start, empty.end), (0x2f91, 1, 1))
        entries = self.check_function_map(16, 19, [(0xd2a, 'PIXEL_MASK')])
        self.assertEqual(entries[0xd32], 'DECODE_PLANAR')
        calls = [off for _, seg, off in self.image.calls() if seg == 0x2f91]
        self.assertEqual(len(calls), 60)
        self.assertEqual({off: entries[off] for off in calls}, {
            0x154: 'BLIT_BITMAP', 0x82a: 'LOAD_BITMAP', 0x8e3: 'FREE_BITMAP',
            0xa5d: 'EVICT_BITMAP', 0xac9: 'GET_BITMAP', 0xb65: 'BITMAP_COUNT',
            0xebd: 'TILE_BITMAP',
        })

    def test_bitmap_tables(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        start = word(linked, 8) * 16 + self.image.segments[16].base
        self.assertEqual(linked[start+0xd2a:start+0xd32], bytes(128 >> i for i in range(8)))
        # Both expansion paths support the same five video modes.
        for table, expand, error in [(0x258, 0x243, 0x250), (0x535, 0x3dd, 0x3e9)]:
            for mode in range(2, 16):
                target = word(linked, start + table + 2 * (mode - 2))
                self.assertEqual(target, expand if mode in (2, 11, 12, 13, 14) else error)

    def test_bitmap_state(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        state = self.image.segments[32]
        start = base + state.base
        self.assertEqual(self.map_entries(32), {
            0: 'BITMAP_BANKS', 0x64: 'BITMAP_BANK_PADDING', 0x70: 'BITMAP_CACHE',
        })
        self.assertEqual(linked[start:start+state.end], bytes(50*2 + 12 + 500*8))

        # All slots start empty. Check how 2F91 indexes each array,
        # since the zero bytes alone cannot distinguish their layouts.
        bitmap = self.image.segments[16]
        code = linked[base+bitmap.base:base+bitmap.base+bitmap.end]
        refs = [off for off, para in relocation_records(linked)
                if para == bitmap.paragraph and word(code, off) == state.paragraph]
        self.assertEqual(len(refs), 36)
        # ADD BX,BX for word handles, SHL BX,3 for eight-byte slots.
        self.assertEqual(sum(code[i-3:i-1] == b'\x03\xdb' for i in refs), 17)
        self.assertEqual(sum(code[i-4:i-1] == b'\xc1\xe3\x03' for i in refs), 19)

    def test_ems_functions(self):
        # Nine heap routines omit the BP frame. Check those by their actual
        # near-call targets, including the two far entries called via PUSH CS.
        entries = self.map_entries(17)
        self.assertEqual(len(entries), 28)
        calls = [off for _, seg, off in self.image.calls() if seg == 0x3087]
        self.assertEqual(len(calls), 39)
        self.assertEqual({off: entries[off] for off in calls}, {
            0x099: 'ALLOCATE_LOCAL', 0x0f0: 'FREE_LOCAL', 0x186: 'MAP_EMS',
            0x1db: 'CREATE_EMS', 0x292: 'RELEASE_MEMORY', 0x2ef: 'ALLOCATE_EMS',
            0x347: 'FREE_EMS', 0x4a5: 'PREPARE_EMS', 0x4c7: 'RELEASE_DEFAULT_EMS',
            0x4db: 'RESTORE_EMS',
        })
        seg = self.image.segments[17]
        start = self.image.header + seg.base
        code = self.image.data[start:start+seg.end]
        prologues = {m.start() for m in re.finditer(b'\x55\x8b\xec', code)}
        targets = set()
        for site in (0x31e, 0x361, 0x549, 0x54e, 0x575, 0x593, 0x5c0,
                     0x6a9, 0x6b4, 0x6b9, 0x6c8, 0x6dc, 0x6e6, 0x6ed, 0x715):
            self.assertEqual(code[site], 0xe8)
            targets.add((site + 3 + word(code, site+1)) & 0xffff)
        self.assertEqual(targets, {off for off, name in entries.items() if name.startswith('HEAP_')})
        self.assertEqual(entries.keys(), prologues | targets)

    def test_ems_data(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        ranges = [('bitmap flags', 0x4f138, 0x4f13a), ('EMS data', 0x4f13a, 0x4f232)]
        compare(self.image, linked, ranges)
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(word(linked, ds+0x3fe8), 7)
        self.assertEqual(linked[ds+0x3ff4:ds+0x3ffc], b'EMMXXXX0')
        self.assertEqual(linked[ds+0x4014:ds+0x40dc], bytes(100 * 2))
        linked[ds+0x40e0] ^= 1
        with self.assertRaisesRegex(ValueError, 'EMS data at 0x4f230'):
            compare(self.image, linked, ranges)

    def test_mouse_functions(self):
        entries = self.check_function_map(18, 39)
        calls = [off for _, seg, off in self.image.calls() if seg == 0x30fc]
        self.assertEqual(len(calls), 95)
        self.assertEqual({off: entries[off] for off in calls}, {
            0x000c: 'STIPPLE_RECT', 0x0198: 'INIT_MOUSE', 0x029f: 'CLOSE_MOUSE',
            0x02f2: 'LOAD_CURSORS', 0x03cb: 'CURSOR_MODE', 0x04d8: 'SHOW_CURSOR',
            0x053a: 'HIDE_CURSOR', 0x055f: 'MOUSE_PALETTE', 0x0579: 'MOUSE_UPDATE',
            0x0880: 'MOUSE_RECT', 0x0a39: 'READ_INPUT', 0x0c62: 'MOUSE_POSITION',
            0x0d13: 'SET_MOUSE_FLAGS', 0x0d37: 'SELECT_CURSOR', 0x0e04: 'MOUSE_SPEED',
            0x1e72: 'SPLIT_SCREEN', 0x2111: 'SNAPSHOT', 0x2376: 'DRAW_PANEL',
        })
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        start = word(linked, 8) * 16 + self.image.segments[18].base
        # init_mouse passes far pointers to the mouse driver and timer.
        for site, handler in [(0x270, 'MOUSE_CALLBACK'), (0x27d, 'POLL_BUTTONS')]:
            self.assertEqual(linked[start+site:start+site+4], b'\x68\xfc\x30\x68')
            self.assertEqual(entries[word(linked, start+site+4)], handler)
        # The four unused modes branch through a shared jump to the error exit.
        self.assertEqual(linked[start+0x2089:start+0x209b],
                         pack('<9H', 0x1e95, *[0x1ed1]*4, 0x1ea1, 0x1ead, 0x1eb9, 0x1ec5))

    def test_mouse_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('mouse data', 0x4f232, 0x4f242)])
        base = word(linked, 8) * 16
        ds = base + self.image.segments[83].base
        self.assertEqual(linked[ds+0x40e2:ds+0x40f2], b'P\0\0\0wb\0\0.LBM\0rb\0')

    def test_mouse_state(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        state = self.image.segments[33]
        start = base + state.base
        data = linked[start:start+state.end]
        # A byte comparison alone cannot distinguish the two initial
        # values of 4 or detect a swap of zero-initialized fields.
        self.assertEqual(self.map_entries(33), {
            0x00: 'MS_DELAY', 0x02: 'MS_STEP', 0x04: 'MS_PAGE', 0x28: 'MS_BUTTON',
            0x38: 'MS_FRAMES', 0x3a: 'MS_COUNT', 0x3c: 'MS_HOTSPOTS',
            0x40: 'MS_CAPACITY', 0x42: 'MS_SELECTED', 0x44: 'MS_HIDDEN',
            0x46: 'MS_PALETTE', 0x4a: 'MS_LOCK', 0x4c: 'MS_FROM_MOUSE',
            0x4e: 'MS_LEFT', 0x50: 'MS_RIGHT', 0x52: 'MS_FLAGS',
            0x54: 'MS_FLIPPING', 0x56: 'MS_REPLACE', 0x58: 'MS_RESERVED',
            0x60: 'MS_FORM', 0x65: 'MS_ILBM', 0x6a: 'MS_BMHD',
            0x6f: 'MS_CMAP', 0x74: 'MS_BODY', 0x79: 'MS_COLORS',
            0x7b: 'MS_PLANES', 0x7d: 'MS_HEIGHT',
        })
        self.assertEqual(data[:0x60], pack('<HH', 4, 4) + bytes(0x5c))
        self.assertEqual(data[0x60:0x79], b'FORM\0ILBM\0BMHD\0CMAP\0BODY\0')
        self.assertEqual(unpack_from('<3H', data, 0x79), (0, 0, 0))

        mouse = self.image.segments[18]
        code = linked[base+mouse.base:base+mouse.base+mouse.end]
        refs = sorted(off for off, para in relocation_records(linked)
                      if para == mouse.paragraph and word(code, off) == state.paragraph)
        self.assertEqual(len(refs), 191)
        self.assertEqual(sum(0x198 <= off < 0x1765 for off in refs), 165)
        capture = [off for off in refs if 0x19d7 <= off < 0x1e72]
        self.assertEqual(len(capture), 26)
        # iff_write(file, tag, 4) pushes length, segment and offset.
        tags = [word(code, off+3) for off in capture
                if code[off-3:off] == b'\x6a\x04\x68' and code[off+2] == 0x68]
        self.assertEqual(tags, [0x60, 0x65, 0x6a, 0x6f, 0x74])

    def test_config_functions(self):
        entries = self.check_function_map(19, 17)
        self.assertEqual(entries, {
            0x007: 'BEGIN_CHUNK', 0x108: 'END_CHUNK', 0x206: 'READ_CONFIG',
            0x498: 'READ_I8', 0x4a8: 'READ_U8', 0x4b8: 'READ_I16', 0x4d6: 'READ_U16',
            0x4f4: 'READ_I32', 0x515: 'READ_U32', 0x536: 'READ_STRING',
            0x580: 'WRITE_I8', 0x598: 'WRITE_U8', 0x5b0: 'WRITE_I16', 0x5c8: 'WRITE_U16',
            0x5e0: 'WRITE_I32', 0x5f8: 'WRITE_U32', 0x610: 'WRITE_STRING',
        })
        calls = [off for _, seg, off in self.image.calls() if seg == 0x336b]
        self.assertEqual(len(calls), 294)
        self.assertEqual(set(calls), entries.keys() - {0x4f4, 0x5e0})
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        start = word(linked, 8) * 16 + self.image.segments[19].base
        # Sound driver cases precede the key table. VideoDrv and KeyDrv
        # both jump directly to the next fgets, retaining the line count.
        self.assertEqual(linked[start+0x476:start+0x486], pack('<8H', *range(0x301, 0x379, 15)))
        self.assertEqual(linked[start+0x486:start+0x498],
                         pack('<9H', 0x44c, 0x2d1, 0x379, 0x3a7, 0x44c,
                              0x3be, 0x3ea, 0x41d, 0x433))

    def test_config_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('config data', 0x4f242, 0x4f395)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x40f2:ds+0x40f7], b'####\0')
        self.assertEqual(linked[ds+0x40f8:ds+0x410c], pack('<3h', 8, -2, -2) + bytes(14))
        for offset, names in [
            (0x410c, b'VideoDrv SoundDrv AudioDrv JoyDrv KeyDrv MouseDrv MemoryDrv Override Demo'),
            (0x411e, b'STD.DRV TANDY.DRV ADL.DRV MT32.DRV SBPRO.DRV IBMPS1.DRV PROAUDIO.DRV GENMIDI.DRV'),
            (0x412e, b'AUDBLAST.DRV AUDPS1.DRV AUDTANDY.DRV AUDPRO.DRV'),
        ]:
            for i, name in enumerate(names.split()):
                start = ds + word(linked, ds + offset + 2*i)
                self.assertEqual(linked[start:start+len(name)+1], name + b'\0')

    def test_chunk_state(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        state = self.image.segments[34]
        start = base + state.base
        self.assertEqual(self.map_entries(34), {
            0: 'CHUNK_DEPTH', 2: 'HAS_CHILDREN', 6: 'PAYLOAD_START',
        })
        self.assertEqual(linked[start:start+state.end], pack('<H2h2l', 0, 0, 0, 0, 0))

        # The zero-filled state alone cannot establish the array strides.
        # 336B doubles BX for a child flag and shifts it by two for a position.
        writer = self.image.segments[19]
        code = linked[base+writer.base:base+writer.base+writer.end]
        refs = [off for off, para in relocation_records(linked)
                if para == writer.paragraph and word(code, off) == state.paragraph]
        self.assertEqual(len(refs), 18)
        for first, last, count, flags, positions in [
            (0x007, 0x108, 10, 2, 2),  # begin_chunk
            (0x108, 0x206, 8, 1, 2),   # end_chunk
        ]:
            sites = [off for off in refs if first <= off < last]
            self.assertEqual(len(sites), count)
            self.assertEqual(sum(code[i-3:i-1] == b'\x03\xdb' for i in sites), flags)
            self.assertEqual(sum(code[i-4:i-1] == b'\xc1\xe3\x02' for i in sites), positions)

    def test_string_functions(self):
        entries = self.check_function_map(20, 52)
        calls = [off for _, seg, off in self.image.calls() if seg == 0x33d1]
        self.assertEqual(len(calls), 468)
        self.assertEqual(len(set(calls)), 36)
        self.assertTrue(set(calls) <= entries.keys())
        for offset, name in [
            (0x0006, 'INIT_STRINGS'), (0x00a6, 'CLOSE_STRINGS'), (0x0133, 'STRING_TABLE'),
            (0x0222, 'LOAD_STRINGS'), (0x04bb, 'RELEASE_STRINGS'), (0x0700, 'GET_STRING'),
            (0x0769, 'NEAR_STRING'), (0x085a, 'LOAD_FONT'), (0x08be, 'FREE_FONT'),
            (0x08ee, 'SELECT_FONT'), (0x09dd, 'FONT_HEIGHT'), (0x0a1a, 'FAR_LENGTH'),
            (0x0da5, 'FAR_NUMBER'), (0x0f4d, 'DRAW_TEXT_BOX'), (0x110f, 'LAYOUT_TEXT'),
            (0x168f, 'CARET_BOUNDS'), (0x1a43, 'TEXT_AT_POINT'), (0x1cdc, 'REGISTER_STYLE'),
        ]:
            self.assertEqual(entries[offset], name)
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        start = word(linked, 8) * 16 + self.image.segments[20].base
        # add_resource receives the far callbacks as two immediate pushes.
        for site, name in [(0x1ea, 'EVICT_STRINGS'), (0x8a0, 'EVICT_FONT')]:
            self.assertEqual(linked[start+site:start+site+4], b'\x68\xd1\x33\x68')
            self.assertEqual(entries[word(linked, start+site+4)], name)

    def test_text_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('text data', 0x4f396, 0x4f39d)])
        base = word(linked, 8) * 16
        ds = base + self.image.segments[83].base
        self.assertEqual(linked[ds+0x4246:ds+0x424d], b'rb\0\0rb\0')

    def test_text_state(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        state = self.image.segments[35]
        start = base + state.base
        data = linked[start:start+state.end]
        self.assertEqual(self.map_entries(35), {
            0: 'TABLE_LIMIT', 2: 'TABLES', 6: 'BUFFER_COUNT', 8: 'BUFFER_SLOT',
            0x0a: 'NEAR_BUFFERS', 0x0c: 'TEXT_RESERVED', 0x10: 'LINE_STARTS',
            0xd8: 'LAST_BOX', 0xf0: 'LAST_LAYOUT', 0xfe: 'BLANK',
            0x100: 'STYLES', 0x3ee: 'STYLE_RESERVED', 0x3f0: 'DEFAULT_STYLE',
        })
        self.assertEqual(data[:0x100], bytes(0xfe) + b' \0')
        self.assertEqual(data[0x100:0x3f0], bytes(25*30 + 2))
        self.assertEqual(data[0x408:], bytes(4))

        # 33D1 uses 444A for string resources, line layout and styles.
        text = self.image.segments[20]
        refs = [off for off, para in relocation_records(linked)
                if para == text.paragraph and word(linked, base+text.base+off) == state.paragraph]
        self.assertEqual(len(refs), 71)
        for first, last, count in [(0x006, 0x85a, 26), (0xf4d, 0x1cdc, 18), (0x1cdc, 0x1f37, 27)]:
            self.assertEqual(sum(first <= off < last for off in refs), count)

        # The default methods point back into 33D1. TLINK emits their
        # segment fixups in reverse order within one OMF record.
        fixups = [off for off, para in relocation_records(linked) if para == state.paragraph]
        self.assertEqual(fixups, [0x406, 0x402, 0x3fe, 0x3fa, 0x3f6, 0x3f2])
        entries = self.map_entries(20)
        for i, name in enumerate(['DEFAULT_TEXT_DRAW', 'DEFAULT_CARET', 'DEFAULT_CHAR_WIDTH',
                                  'DEFAULT_CHAR_HEIGHT', 'DEFAULT_WIDTH', 'DEFAULT_HEIGHT']):
            offset, paragraph = unpack_from('<HH', data, 0x3f0 + 4*i)
            self.assertEqual(paragraph, text.paragraph)
            self.assertEqual(entries[offset], name)

    def test_animation_functions(self):
        entries = self.check_function_map(21, 10)
        calls = [off for _, seg, off in self.image.calls() if seg == 0x35e3]
        self.assertEqual(len(calls), 303)
        self.assertEqual({off: entries[off] for off in calls}, {
            0x003: 'LOAD_ANIMATION', 0x178: 'FREE_ANIMATION', 0x1dd: 'DRAW_ANIM',
            0x309: 'FRAME_END', 0x371: 'ANIM_START', 0x3ec: 'ANIM_BOUNDS',
        })
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        start = word(linked, 8) * 16 + self.image.segments[21].base
        # load_animation passes a far eviction callback to add_resource.
        self.assertEqual(linked[start+0x44:start+0x48], b'\x68\xe3\x35\x68')
        self.assertEqual(entries[word(linked, start+0x48)], 'EVICT_ANIMATION')
        for site, name in [(0x12a, 'ANIMATION_BITMAPS'), (0x1ee, 'ANIMATION_DATA'),
                           (0x2b7, 'DRAW_COMMANDS'), (0x2ea, 'DRAW_ANIM')]:
            self.assertEqual(linked[start+site-1:start+site+1], b'\x0e\xe8')
            target = (site + 3 + word(linked, start+site+1)) & 0xffff
            self.assertEqual(entries[target], name)
        # Commands 2..6 draw a bitmap, box or line, play sound or stop sound.
        self.assertEqual(linked[start+0x6c6:start+0x6d0],
                         pack('<5H', 0x4d4, 0x569, 0x5f5, 0x66f, 0x686))

    def test_animation_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('anim tags', 0x4f39e, 0x4f3ad)])
        base = word(linked, 8) * 16
        ds = base + self.image.segments[83].base
        self.assertEqual(linked[ds+0x424e:ds+0x425d], b'TAG:\0ANM:\0TAG:\0')
        table = self.image.segments[36]
        sizes = base + table.base
        self.assertEqual(self.map_entries(36), {0: 'COMMAND_WORDS'})
        self.assertEqual(linked[sizes:sizes+14], pack('<7H', 1, 1, 6, 7, 6, 2, 2))
        anim = self.image.segments[21]
        code = linked[base+anim.base:base+anim.base+anim.end]
        refs = sorted(off for off, para in relocation_records(linked)
                      if para == anim.paragraph and word(code, off) == table.paragraph)
        # One lookup in draw_commands, three in animation_data and one
        # in animation_bitmaps. All five double the opcode to index words.
        self.assertEqual(refs, [0x69d, 0x9d3, 0x9ff, 0xabb, 0xbb4])
        for off in refs:
            self.assertEqual(code[off-3:off], b'\x03\xdb\xb8')
            self.assertEqual(code[off+2:off+9], b'\x8e\xc0\x26\x8b\x87\0\0')
        # Opcode 6 is absent from RESOURCE.001. Its handler pushes the
        # word following the opcode and calls halt_sound.
        self.assertEqual(code[0x689:0x68e], b'\x26\xff\x77\x02\x9a')
        target, segment = unpack_from('<HH', code, 0x68e)
        self.assertEqual(segment, 0x1fad)
        self.assertEqual(self.map_entries(11)[target], 'HALT_SOUND')

    def test_animation_command_streams(self):
        path = ROOT / 'game' / 'RESOURCE.001'
        if not path.is_file():
            self.skipTest('Installed animation resources unavailable')
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        table = word(linked, 8) * 16 + self.image.segments[36].base
        lengths = unpack_from('<7H', linked, table)
        self.assertTrue(all(lengths))
        archive = path.read_bytes()
        cursor = animations = frames = 0
        while cursor < len(archive):
            name, size = unpack_from('<13sI', archive, cursor)
            start = cursor + 17
            cursor = start + size
            if archive[start:start+4] != b'ANM:':
                continue
            with self.subTest(resource=name.split(b'\0')[0]):
                animations += 1
                length, magic, version, orders, count, tags, nbytes = unpack_from(
                    '<I2s5H', archive, start+4)
                self.assertEqual(magic, b'TB')
                self.assertIn(version, (1000, 1001))
                # On disk each ten-byte frame ends in a word offset into
                # the command stream, after the optional order and tag lists.
                first = start + 24 + orders*2
                commands = first + count*10 + tags*4
                self.assertEqual(commands + nbytes, start + 8 + length)
                stream = unpack_from(f'<{nbytes//2}H', archive, commands)
                pos = 0
                for i in range(count):
                    self.assertEqual(pos, word(archive, first + i*10 + 8))
                    while stream[pos] != 0:
                        self.assertIn(stream[pos], range(2, 7))
                        pos += lengths[stream[pos]]
                    pos += lengths[0]
                self.assertEqual(stream[pos:], (1,))
                frames += count
        self.assertEqual(cursor, len(archive))
        self.assertEqual((animations, frames), (433, 5583))

    def test_event_functions(self):
        entries = self.check_function_map(22, 50)
        calls = [off for _, seg, off in self.image.calls() if seg == 0x36a0]
        self.assertEqual((len(calls), len(set(calls))), (601, 39))
        self.assertTrue(set(calls) <= entries.keys())
        for offset, name in [
            (0x0007, 'INIT_EVENTS'), (0x0291, 'ADD_TAG'), (0x0b45, 'ADD_WIDGET'),
            (0x0d52, 'REMOVE_WIDGET'), (0x0f43, 'FIND_WIDGET'), (0x0f99, 'ENABLE_WIDGET'),
            (0x101c, 'SET_WIDGET_DIRTY'), (0x1093, 'DISPATCH_EVENTS'),
            (0x1315, 'DRAW_WIDGETS'), (0x141f, 'FIND_GROUP'), (0x14c5, 'POSITION_CARET'),
            (0x15ec, 'WIDGET_ORDER'), (0x174d, 'MOVE_FOCUS'), (0x18b0, 'FOCUS_DEFAULT'),
            (0x1a43, 'RANDOM_WORD'), (0x1ef1, 'START_STREAM'), (0x2582, 'TRANSLATE_KEY'),
        ]:
            self.assertEqual(entries[offset], name)
        # Two input hooks are stored in DGROUP. The stream timer is passed on the stack.
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        start = word(linked, 8) * 16 + self.image.segments[22].base
        for offset, slot, name in [(0x1b5e, 0x806e, 'REPLAY_INPUT'),
                                   (0x1d59, 0x8072, 'RECORD_INPUT')]:
            ptr = start + offset
            self.assertEqual(linked[ptr:ptr+10],
                             pack('<5H', 0x06c7, slot+2, 0x36a0, 0x06c7, slot))
            self.assertEqual(entries[word(linked, ptr+10)], name)
        self.assertEqual(linked[start+0x20ac:start+0x20b0], b'\x68\xa0\x36\x68')
        self.assertEqual(entries[word(linked, start+0x20b0)], 'STREAM_TICK')

    def test_event_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('event data', 0x4f3ae, 0x4f3cb)])
        base = word(linked, 8) * 16
        ds = base + self.image.segments[83].base
        self.assertEqual(linked[ds+0x425e:ds+0x427b],
                         b'rb\0\0wb\0ab\0' + bytes(4) + b'SX_0000.RAW\0rb\0')

    def test_event_state(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        state = self.image.segments[37]
        start = base + state.base
        self.assertEqual(self.map_entries(37), {
            0: 'TAB_ORDER', 0x400: 'RANDOM_A', 0x402: 'RANDOM_B', 0x404: 'RANDOM_TABLE',
        })
        self.assertEqual(linked[start:start+0x400], bytes(512*2))
        events = self.image.segments[22]
        code = linked[base+events.base:base+events.base+events.end]
        refs = sorted(off for off, para in relocation_records(linked)
                      if para == events.paragraph and word(code, off) == state.paragraph)
        self.assertEqual(len(refs), 19)
        self.assertEqual(sum(0x15ec <= off < 0x1a43 for off in refs), 11)
        # Each segment load in random_word precedes an ES-relative access.
        accesses = [word(code, off+7) for off in refs if 0x1a43 <= off < 0x1aeb]
        self.assertEqual(accesses, [0x400, 0x404, 0x402, 0x404, 0x402, 0x402, 0x400, 0x400])

        # Checkpoints from the 16-bit Borland build cover both index wraps
        # and a second pass that reads the modified table.
        a, b, *table = unpack_from('<58H', linked, start+0x400)
        self.assertEqual((a, b), (24, 55))
        values = []
        for _ in range(112):
            table[b] = (table[b] + table[a]) & 0xffff
            values.append(table[b])
            a, b = (a+1) % 56, (b+1) % 56
        self.assertEqual(values[:2], [0xea0b, 0x2ab1])
        self.assertEqual(values[31:33], [0x942d, 0x59d7])
        self.assertEqual(values[55:57], [0x7aa1, 0x07de])
        self.assertEqual(values[-1], 0x7496)

    def test_interface_functions(self):
        entries = self.check_function_map(23, 18)
        calls = [off for _, seg, off in self.image.calls() if seg == 0x3908]
        self.assertEqual(len(calls), 141)
        self.assertEqual({off: entries[off] for off in calls}, {
            0x000a: 'LOAD_INTERFACE', 0x03c5: 'UNLOAD_INTERFACE', 0x04b7: 'WIDGET_BOUNDS',
            0x067c: 'SET_WIDGET_FRAME', 0x06b3: 'DRAW_WIDGET_FRAME', 0x0721: 'BIND_WIDGET',
            0x082b: 'INIT_BUTTON', 0x0958: 'INIT_EDIT', 0x1375: 'DRAW_EDIT',
            0x155d: 'SET_EDIT_TEXT', 0x15bc: 'SET_EDIT_FONT', 0x15fb: 'MOVE_INTERFACE',
            0x168f: 'ADJUST_WIDGETS',
        })
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        start = word(linked, 8) * 16 + self.image.segments[23].base
        # Scan codes 77 through 83 include Right, End, Down, Page Down and Delete.
        self.assertEqual(linked[start+0x1367:start+0x1375],
                         pack('<7H', 0xe92, 0xf6c, 0xdde, 0xe11, 0xdde, 0xf6c, 0xf2d))

    def test_interface_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        compare(self.image, linked, [('iface data', 0x4f3cc, 0x4f3d8)])
        ds = base + self.image.segments[83].base
        self.assertEqual(linked[ds+0x427c:ds+0x4288], b'ITF:\0\0' + b'00000\0')

    def test_edit_state(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        state = self.image.segments[38]
        self.assertEqual(self.map_entries(38), {0: 'EDIT_STATE'})
        start = base + state.base
        self.assertEqual(linked[start:start+state.end], bytes(26))

        # All fields start at zero. Verify the offsets used by the code
        # that restores the appearance, copies the two far text pointers
        # and saves the caret rectangle.
        editor = self.image.segments[23]
        code = linked[base+editor.base:base+editor.base+editor.end]
        refs = [off for off, para in relocation_records(linked)
                if para == editor.paragraph and word(code, off) == state.paragraph]
        self.assertEqual(len(refs), 36)
        self.assertEqual(sum(0xa8f <= off < 0x1375 for off in refs), 30)
        self.assertEqual(sum(0x1375 <= off < 0x1524 for off in refs), 6)
        self.assertEqual([word(code, i) for i in (0xae5, 0xb05, 0xaf7)], [0, 2, 4])
        self.assertEqual([word(code, i) for i in (0xbe8, 0xbe4, 0xbf6, 0xbf2)], [6, 8, 10, 12])
        self.assertEqual([word(code, i) for i in (0xca7, 0xcb1, 0xcbb)], [20, 22, 24])
        # Capture, deletion, insertion and caret movement request two redraws.
        for site, field in [(0xbb9, 14), (0xf57, 16), (0x1129, 16), (0xcc2, 18)]:
            self.assertEqual(unpack_from('<HH', code, site), (field, 2))

        goal = base + self.image.segments[13].base
        self.assertEqual(word(linked, goal+0x605), state.paragraph)
        self.assertEqual([word(linked, goal+i) for i in (0x60c, 0x616)], [14, 16])

        # The linked paint_editor overlay uses FBOV byte indices in
        # place of resident paragraphs. Check the first field per fixup.
        overlay = self.image.overlays[50]
        end, _, _ = fbov_directory(linked)
        start = end + overlay.offset - self.image.fbov
        source = linked[start:start+overlay.size]
        sites = sorted(i for i in overlay.fixups if word(source, i) == 38*8)
        self.assertEqual([word(source, i+7) for i in sites], [14, 14, 16, 16, 8, 18, 18])

    def test_toggle_widget(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(self.check_function_map(7, 2), {0xa: 'TOGGLE_EVENT', 0xb1: 'SET_TOGGLE'})
        base = word(linked, 8) * 16
        start = base + self.image.segments[7].base
        # set_toggle looks up the control by ID, then checks for type 3.
        self.assertEqual(unpack_from('<BHH', linked, start+0xbe), (0x9a, 0x0f43, 0x36a0))
        self.assertEqual(self.map_entries(22)[0xf43], 'FIND_WIDGET')
        self.assertEqual(linked[start+0xd4:start+0xd9], bytes.fromhex('26837f0e03'))
        self.assertEqual([(off, para) for off, para in relocation_records(linked)
                          if para == 0x1426], [(0xc1, 0x1426)])
        self.assertEqual(sum(seg == 0x1426 and off == 0xb1
                             for _, seg, off in self.image.calls()), 98)

    def test_widget_classes(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        table = ('classes', 0x47780, 0x477ee)
        self.assertEqual(check_ordered_range(self.image, linked, *table), (110, 18))
        start = word(linked, 8) * 16 + self.image.segments[31].base
        self.assertEqual(word(linked, start+0xd0), 6)
        entries = self.map_entries(23)
        for i, size in enumerate([20, 12, 12, 14, 42, 12]):
            record = start + 0xd2 + i * 18
            self.assertEqual(word(linked, record+16), size)
            self.assertEqual(unpack_from('<HH', linked, record), (0x20, 0x452a))
            draw = 0x4d if i == 4 else 0x52
            self.assertEqual(unpack_from('<HH', linked, record+8), (draw, 0x452a))
            if i == 3:
                self.assertEqual(linked[record+12:record+16], pack('<HH', 10, 0x1426))
            else:
                self.assertEqual(word(linked, record+14), 0x3908)
                self.assertEqual(entries[word(linked, record+12)],
                                 {0: 'CUSTOM_EVENT', 4: 'EDIT_EVENT'}.get(i, 'BUTTON_EVENT_HANDLER'))
        # Reordering two pointers must fail even though all relocation sites are present.
        sites = [word(linked, 24) + 4*i for i, (off, para) in enumerate(relocation_records(linked))
                 if para == 0x422b and 0xd0 <= off < 0x13e]
        a, b = sites[:2]
        bad = bytearray(linked)
        bad[a:a+4], bad[b:b+4] = bad[b:b+4], bad[a:a+4]
        with self.assertRaisesRegex(ValueError, 'relocation encoding or order'):
            check_ordered_range(self.image, bad, *table)

    def test_resident_ui_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        start = word(linked, 8) * 16 + self.image.segments[31].base
        data = linked[start:start+0x1148]
        entries = self.map_entries(31)
        # Displacements used by the resident code and overlay callers.
        for offset, label in [
            (0, 'CURSOR_POINTS'), (0xd0, 'WIDGET_TYPE_COUNT'), (0xd2, 'WIDGET_TYPES'),
            (0x140, 'SHADOW_STYLE'), (0x15c, 'HIGHLIGHT_STYLE'),
            (0x180, 'CONTROL_BOX'), (0x1a0, 'TIP_WIDGET'), (0x1d0, 'MENU_BOX'),
            (0x1f0, 'INVENTORY_ORDER'), (0x422, 'INVENTORY_SLOTS'),
            (0x4a0, 'FILE_INDICES'), (0x5a0, 'FILE_PATH'),
            (0x5f0, 'CHOICE_BOX'), (0x608, 'PART_CHOICES'),
            (0x670, 'HINT_COUNT'), (0x672, 'HINTS'), (0xe9a, 'HINT_WIDGETS'),
            (0xfe0, 'PROGRESS'), (0x1120, 'TOUR_WIDGET'),
        ]:
            self.assertEqual(entries[offset], label)
        self.assertEqual(data[:0xd0], bytes(0xd0))
        self.assertEqual(data[0x178:0x1f0], bytes(0x78))
        self.assertEqual(data[0x422:], bytes(0x1148-0x422))
        order = unpack_from('<281h', data, 0x1f0)
        self.assertEqual(order[-1], -1)
        self.assertEqual(set(range(281)) - set(order), {20, 41, 49, 55, 72, 149})
        self.assertEqual({i for i in order if order.count(i) > 1}, {63, 203, 205, 271, 280})

    def test_file_functions(self):
        entries = self.check_function_map(24, 7)
        calls = [off for _, seg, off in self.image.calls() if seg == 0x3a7f]
        self.assertEqual(len(calls), 23)
        self.assertEqual({off: entries[off] for off in calls}, {
            0x000e: 'CHANGE_DIRECTORY', 0x007a: 'LIST_FILES', 0x040d: 'FREE_FILE_LIST',
            0x0454: 'GET_DIRECTORY', 0x0493: 'REMOVE_FILE', 0x04cb: 'RENAME_FILE',
            0x0522: 'DRIVE_TYPE',
        })

    def test_file_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        compare(self.image, linked, [('file data', 0x4f3d8, 0x4f3f0)])
        ds = base + self.image.segments[83].base
        self.assertEqual(linked[ds+0x4288:ds+0x42a0],
                         b'[?:]\0\\\0*.*\0<..>\0>\0\\\0*.*\0')

    def test_file_list_state(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        state = self.image.segments[39]
        self.assertEqual(self.map_entries(39), {0: 'FILE_NAMES'})
        start = base + state.base
        self.assertEqual(linked[start:start+state.end], pack('<HH', 0, 0))

        files = self.image.segments[24]
        code = linked[base+files.base:base+files.base+files.end]
        refs = sorted(off for off, para in relocation_records(linked)
                      if para == files.paragraph and word(code, off) == state.paragraph)
        self.assertEqual(refs, [0x87, 0x2b4, 0x411, 0x429, 0x440])
        # Both entry guards OR the offset and segment to test for null.
        for off in (0x87, 0x411):
            self.assertEqual(code[off+4:off+13], bytes.fromhex('26a10000 260b060200'))
        # Save DX:BX, push the pointer for deallocate, then clear both words.
        self.assertEqual(code[0x2bb:0x2c5], bytes.fromhex('2689160200 26891e0000'))
        self.assertEqual(code[0x42d:0x437], bytes.fromhex('26ff360200 26ff360000'))
        self.assertEqual(code[0x444:0x452], bytes.fromhex('26c70602000000 26c70600000000'))

    def test_frame_functions(self):
        entries = self.check_function_map(25, 25)
        calls = [off for _, seg, off in self.image.calls() if seg == 0x3ad7]
        self.assertEqual(len(calls), 12)
        self.assertEqual({off: entries[off] for off in calls}, {
            0x066e: 'READ_FRAMES', 0x09cc: 'FREE_FRAMES', 0x09dc: 'COUNT_FRAMES',
            0x09fc: 'DRAW_BITMAP', 0x0a92: 'DRAW_TILE', 0x0afe: 'READ_SCREEN',
        })
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16 + self.image.segments[25].base
        code = linked[base:base+0x1897]
        # draw_vqt saves the low nibble but pushes DX from CWD as the offset.
        self.assertEqual(code[0x5c9:0x5d6], bytes.fromhex('52 99 8946fe 58 8946fc ff76fe 52'))
        self.assertEqual(code[0x5d6:0x5d9], b'\x90\x0e\xe8')
        self.assertEqual(entries[(0x5db + word(code, 0x5d9)) & 0xffff], 'OPEN_VQT')
        for site, name in [(0xbc4, 'SCREEN_TREE'), (0xf1c, 'FRAME_TREE'),
                           (0xcd8, 'COPY_PIXELS'), (0xf88, 'COPY_PIXELS')]:
            self.assertEqual(code[site], 0xe8)
            self.assertEqual(entries[(site + 3 + word(code, site+1)) & 0xffff], name)

    def test_frame_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        region = ('frame data', 0x50a48, 0x50a93)
        self.assertEqual(check_ordered_range(self.image, linked, *region), (75, 2))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x58f8:ds+0x5902],
                         pack('<5H', 0x384e, 0xadd, 0x5d8c, 0xadd, 0x105e))
        self.assertEqual(self.map_entries(25)[word(linked, ds+0x5900)], 'READ_BITS')
        self.assertEqual(linked[ds+0x5902:ds+0x5943],
                         b'BMP:SCN:\0BMP:OFF:\0BMP:VQT:\0BMP:OFF:\0BMP:RLE:\0BMP:SCL:\0'
                         b'\0\0SCR:VQT:\0')

    def test_driver_functions(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        seg = self.image.segments[26]
        base = word(linked, 8) * 16 + seg.base
        code = linked[base:base+seg.end]
        entries = self.map_entries(26)
        # One public marks the switch table and its following destructor.
        self.assertEqual(entries.pop(0x2acf), 'SCORE_CASES')
        entries[0x2ad7] = 'FREE_TRACK_LIST'
        self.assertEqual(len(entries), 110)
        prologues = {m.start() for m in re.finditer(b'\x55\x8b\xec', code)}
        self.assertEqual(len(prologues), 62)
        self.assertTrue(prologues <= entries.keys())
        # The 48 register-based sequencer entries have no C stack frame.
        internal = entries.keys() - prologues
        self.assertTrue(all(0x26f <= off < 0x224f for off in internal))
        targets = {(i + 3 + word(code, i+1)) & 0xffff
                   for i in range(0x20d, 0x2403) if code[i] == 0xe8}
        self.assertTrue(internal <= targets | {0x193e})
        calls = [off for _, seg, off in self.image.calls() if seg == 0x3c60]
        self.assertEqual(len(calls), 31)
        self.assertEqual({off: entries[off] for off in calls}, {
            0x32e3: 'DRIVER_RELEASE', 0x3421: 'DRIVER_STOP', 0x35c3: 'DRIVER_VOLUME',
            0x35df: 'DRIVER_POSITION', 0x360e: 'DRIVER_LEVEL', 0x3687: 'DRIVER_LOAD',
            0x3a2e: 'DRIVER_PLAY', 0x3c20: 'START_DRIVERS', 0x3cdc: 'STOP_DRIVERS',
            0x3f6f: 'RESIZE_BLOCK',
        })
        # install_tick takes a far pointer pushed as two immediates.
        for site, name in [(0x32b2, 'DRIVER_TICK'), (0x3c94, 'MUSIC_TICK')]:
            self.assertEqual(word(code, site), 0x3c60)
            self.assertEqual(entries[word(code, site+4)], name)
        self.assertEqual((word(code, 0x3cb8), word(code, 0x3cbc)), (0, 0x1364))

    def test_driver_tables(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        region = ('driver data', 0x50a94, 0x50b81)
        self.assertEqual(check_ordered_range(self.image, linked, *region), (237, 0))
        base = word(linked, 8) * 16
        ds = base + self.image.segments[83].base
        tags = b'STD TAN ADL M32 SBP PS1 PRO GMD NLD ASB APS ATD APA ADS'.split()
        for i, tag in enumerate(tags):
            offset = word(linked, ds + 0x5958 + 2*i)
            self.assertEqual(linked[ds+offset:ds+offset+5], tag + b':\0')
        self.assertEqual(word(linked, ds+0x59ee), 11025)
        curve = linked[ds+0x59f0:ds+0x5a31]
        self.assertEqual((curve[0], curve[63], curve[64]), (0, 125, 127))
        self.assertTrue(all(a < b for a, b in zip(curve, curve[1:])))

        cs = base + self.image.segments[26].base
        code = linked[cs:cs+0x3fa1]
        self.assertEqual(word(code, 0x293f), 0x2acf)
        for i, device in enumerate((18, 19, 0, 12)):
            case = word(code, 0x2acf + 2*i)
            self.assertEqual(code[case:case+4], b'\xc6\x46\xfb' + bytes([device]))
        for site in (0x2a77, 0x2abf, 0x2cf2):
            self.assertEqual(code[site], 0xe8)
            self.assertEqual((site + 3 + word(code, site+1)) & 0xffff, 0x2ad7)

    def test_overlay_manager(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        entries = self.map_entries(29)
        # map_entries strips the first underscore from each public.
        self.assertEqual(entries, {
            0x0002: '_OVRGROUP', 0x0004: '_DGROUP', 0x000d: '_OVRINIT',
            0x0190: '_OVREXIT', 0x0298: '_INITMODULES', 0x04c3: '_READOVRDISK',
            0x07c2: '_ISOVERLAYMOD', 0x07f8: '_CHECKSTACK', 0x0890: '_CHECKOVERLAY',
            0x08e8: '_OVRINITEMS', 0x0ab2: '_OVRINITEXT', 0x0d0e: '_SWAPOVERLAY',
            0x0d24: '_OVRPREPARE', 0x0d88: '_INITEMS', 0x0e3a: '_INITEMSPAGE',
            0x0e9f: '_EXITEMS', 0x0eca: '_INITEXT', 0x107a: '_INITEXTMEM',
            0x1152: '_EXITEXT', 0x11a6: '_EXTCOPY',
        })
        calls = [(site, entries[off]) for site, seg, off in self.image.calls() if seg == 0x405a]
        self.assertEqual(calls, [(0x197d9, '_OVRINITEMS')])
        self.assertEqual(check_ordered_range(self.image, linked, 'overlay halt',
                                             0x67bc, 0x67f1), (53, 1))
        ds = base + self.image.segments[83].base
        self.assertEqual(word(linked, ds+0x34c), 0x500)
        self.assertEqual(word(linked, ds+0x5a32), 0)
        for offset, name in [(0x61a6, '_OVRPREPARE'), (0x61d6, '_OVREXIT')]:
            self.assertEqual(linked[ds+offset:ds+offset+2], b'\x01\x01')
            self.assertEqual(entries[word(linked, ds+offset+2)], name)
            self.assertEqual(word(linked, ds+offset+4), 0x405a)

    def test_overlay_state(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        state = self.image.segments[42]
        start = base + state.base
        data = linked[start:start+state.end]
        entries = self.map_entries(42)
        for offset, name in [(0x32, '_EMSHANDLE'), (0x86, '_OVRHOOK__'),
                             (0x8c, '_OVRFILENAME'), (0x110, '_OVRTRAP__'),
                             (0x130, '_EXTREC'), (0x140, '_EMSREC'),
                             (0x1a0, '_SEGTABLE__'), (0x49c, '_EXEDATE__')]:
            self.assertEqual(entries[offset], name)

        # OVRMAN installs the initial INT 3Fh handler. OVRDATA's default
        # swap and exit callbacks point at the near and far return stubs.
        self.assertEqual(unpack_from('<HH', data, 2), (0x4f1, 0x405a))
        self.assertEqual(unpack_from('<3H', data, 0x80), (0x1253, 0x1254, 0x1254))
        ret = base + self.image.segments[29].base + 0x1253
        self.assertEqual(linked[ret:ret+2], b'\xc3\xcb')
        self.assertEqual(unpack_from('<HH', data, 0x86), (0x13f0, 0))
        self.assertEqual(linked[base+0x13f0], 0xcb)
        self.assertEqual(data[0x8c:0x10c], bytes(128))
        self.assertEqual(data[0x110:0x112], b'\xcd\x3f')

        # The EMS handle starts invalid. The GDT has six descriptors.
        self.assertEqual(word(data, 0x32), 0xffff)
        descriptors = [(word(data, i), data[i+5]) for i in range(0x4d, 0x7d, 8)]
        self.assertEqual(descriptors, [(0, 0x93)]*2 + [(0xffff, 0x92)]*2 + [(0, 0x93)]*2)
        self.assertEqual(data[0x130:0x150], bytes(32))

    def test_overlay_stub_state(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        stub = self.image.segments[43]
        self.assertEqual(stub, (0x44e8, 0xffff, 4, 0))
        self.assertEqual(check_segment(self.image, linked, 43), (30, 0))
        symbols = (ROOT / 'build' / 'PARTIAL.MAP').read_text(encoding='cp437')
        self.assertRegex(symbols, r'44E80H\s+44E9DH\s+0001EH\s+_STUB_\s+OVRINFO')
        start = base + stub.base
        self.assertEqual(linked[start:start+30], b'\xcd\x3f' + bytes(28))

        # TLINK reports OVRDATA publics relative to the enclosing group.
        group = self.image.segments[42]
        fields = self.map_entries(42)
        for offset, name in [(0, '_OVRTRAP__'), (2, '_OVRMEMORYSWAP'),
                             (4, '_OVRFILEBASE'), (8, '_OVRRETRYSIZE'),
                             (10, '_OVRMINHEAPSIZE'), (12, '_OVRTRAPCOUNT'),
                             (14, '_OVRPROBATION'), (16, '_OVRHEAPPTR'),
                             (18, '_OVRCODELIST'), (20, '_OVRHEAPORG'),
                             (22, '_OVRHEAPEND'), (24, '_OVRDOSHANDLE'),
                             (26, '_OVRLOADCOUNT'), (28, '_OVRLOADLIST')]:
            self.assertEqual(fields[stub.base-group.base+offset], name)

        # InitModules links the code list through ES:12. The loader
        # follows DS:1C to append a stub to the loaded list.
        refs = [(off, para) for off, para in relocation_records(linked)
                if word(linked, base + 16*para + off) == stub.paragraph]
        self.assertEqual(refs, [(0x2a9, 0x405a), (0x73b, 0x405a), (0x158, 0x44f1)])
        manager = base + self.image.segments[29].base
        self.assertEqual(linked[manager+0x2c8:manager+0x2cc], bytes.fromhex('26a31200'))
        self.assertEqual(linked[manager+0x73d:manager+0x742], bytes.fromhex('8ed8 a11c00'))

    def test_overlay_stub_extent(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        base = word(linked, 8) * 16
        # Two alignment bytes belong only to the 44D7 group.
        for offset in (0x1e, 0x1f):
            linked[base+0x44e80+offset] ^= 1
            self.assertEqual(check_segment(self.image, linked, 43), (30, 0))
            with self.assertRaisesRegex(ValueError, '44D7 at'):
                check_segment(self.image, linked, 42)
            linked[base+0x44e80+offset] ^= 1
        _, table, _ = fbov_directory(linked)
        linked[table+8*43] ^= 1
        with self.assertRaisesRegex(ValueError, '44E8 FBOV row'):
            check_segment(self.image, linked, 43)

    def check_overlay_memory_record(self, index, paragraph, name, public, reference):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        record = self.image.segments[index]
        self.assertEqual(record, (paragraph, 0xffff, 4, 0))
        self.assertEqual(check_segment(self.image, linked, index), (16, 0))
        symbols = (ROOT / 'build' / 'PARTIAL.MAP').read_text(encoding='cp437')
        self.assertRegex(symbols, rf'{paragraph:04X}0H\s+{paragraph:04X}FH\s+00010H\s+{name}\s+OVRINFO')
        offset = record.base - self.image.segments[42].base
        self.assertEqual(self.map_entries(42)[offset], public)
        self.assertEqual(unpack_from('<IIIHH', linked, base+record.base), (0, 0, 0, 0, 0))

        # Both swap paths pass the member paragraph to the same allocator.
        refs = [(off, para) for off, para in relocation_records(linked)
                if word(linked, base + 16*para + off) == record.paragraph]
        self.assertEqual(refs, [(reference, 0x405a), (8*index, 0x44f1)])
        manager = base + self.image.segments[29].base
        code = linked[manager:manager+0x1255]
        self.assertEqual(reference + 5 + word(code, reference+3), 0xc2b)
        self.assertEqual(code[0xca6:0xcae], bytes.fromhex('01360800 113e0a00'))
        return code, offset

    def test_extended_overlay_record(self):
        code, offset = self.check_overlay_memory_record(44, 0x44ea, '_EXTSEG_', '_EXTREC', 0xbcd)
        # __OvrInitExt writes the start, limit and cursor with six STOSWs
        # through the group, then installs the read routine and clears the list.
        self.assertEqual(word(code, 0xb70), offset)
        self.assertEqual(code[0xb76:0xb8b], bytes.fromhex(
            '8bc3 ab 8bc1 ab 58 03c3 13d1 ab 8bc2 ab 8bc3 ab 8bc1 ab'))
        self.assertEqual(unpack_from('<HH', code, 0xba2), (offset+12, 0xbfb))
        self.assertEqual(unpack_from('<HH', code, 0xba8), (offset+14, 0))

    def test_expanded_overlay_record(self):
        code, offset = self.check_overlay_memory_record(45, 0x44eb, '_EMSSEG_', '_EMSREC', 0x9c9)
        # __OvrInitEms converts the first page and page count to byte
        # offsets, then stores the limit and resets the cursor to the start.
        self.assertEqual(word(code, 0x978), offset)
        self.assertEqual(code[0x97d:0x99f], bytes.fromhex(
            'b80040 f76608 8bd8 ab 8bca 8bc2 ab b80040 f7660a '
            '03c3 13d1 ab 8bc2 ab 8bc3 ab 8bc1 ab'))
        self.assertEqual(unpack_from('<HH', code, 0x9a1), (offset+12, 0xa48))
        self.assertEqual(unpack_from('<HH', code, 0x9a7), (offset+14, 0))
        # The write and read routines divide by the same 16 KiB page size.
        for site in (0x9e5, 0xa5d):
            self.assertEqual(code[site:site+5], bytes.fromhex('bb0040 f7f3'))

    def test_overlay_vdisk(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        record = self.image.segments[46]
        self.assertEqual(record, (0x44ec, 0xffff, 4, 0))
        self.assertEqual(check_segment(self.image, linked, 46), (80, 0))
        symbols = (ROOT / 'build' / 'PARTIAL.MAP').read_text(encoding='cp437')
        self.assertRegex(symbols, r'44EC0H\s+44F0FH\s+00050H\s+_VDISKSEG_\s+OVRINFO')
        offset = record.base - self.image.segments[42].base
        fields = self.map_entries(42)
        self.assertEqual(fields[offset], '_FAKEVDISK')
        self.assertEqual(fields[offset+0x3f], '_BOOTHANDLER')
        _, table, _ = fbov_directory(linked)
        data = linked[base+record.base:table]
        self.assertEqual(data[0x12:0x1d], b'VDISK FAKE\0')
        self.assertEqual(data[0x2c:0x33], bytes(7))
        self.assertEqual(data[0x37], 1)
        self.assertEqual(data[0x3a:0x3d], bytes(3))
        self.assertEqual(data[0x3f:0x44], bytes.fromhex('2e ff2e 2f00'))
        self.assertEqual(data[0x44:], bytes(12))

        # The non-XMS path saves INT 19h at 002F, points it at 003F
        # and records the 24-bit start and limit. Exit checks ownership.
        refs = [(off, para) for off, para in relocation_records(linked)
                if word(linked, base + 16*para + off) == record.paragraph]
        self.assertEqual(refs, [(0x1106, 0x405a), (0x1128, 0x405a),
                                (0x1188, 0x405a), (0x170, 0x44f1)])
        manager = base + self.image.segments[29].base
        code = linked[manager:manager+0x1255]
        self.assertEqual([word(code, i) for i in (0x1111, 0x111a, 0x1190, 0x1197)],
                         [0x2f, 0x31, 0x2f, 0x31])
        self.assertEqual(unpack_from('<HH', code, 0x111f), (0x64, 0x3f))
        self.assertEqual(unpack_from('<HH', code, 0x1126), (0x66, record.paragraph))
        self.assertEqual([word(code, i) for i in (0x112b, 0x112f, 0x1136, 0x113a)],
                         [0x3a, 0x3c, 0x2c, 0x2e])

    def test_linked_overlay_directory(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        _, table, count = fbov_directory(linked)
        self.assertEqual((table-base, count), (0x44f10, 94))
        self.assertEqual(self.image.segments[47], (0x44f1, 0xffff, 4, 0))
        self.assertEqual(check_segment(self.image, linked, 47), (768, 94))
        symbols = (ROOT / 'build' / 'PARTIAL.MAP').read_text(encoding='cp437')
        self.assertRegex(symbols, r'44F10H\s+4520FH\s+00300H\s+_EXEINFO_\s+OVRINFO')
        # Two symbols share 0490, so keep both names at that address.
        for offset, name in [(0x1a0, '__SEGTABLE__'), (0x490, '__SEGTABEND__'),
                             (0x490, '__EXENAME__'), (0x49c, '__EXEDATE__')]:
            self.assertRegex(symbols, rf'44D7:{offset:04X}\s+{name}\b')
        rows = [unpack_from('<4H', linked, table + 8*i) for i in range(count)]
        self.assertEqual(rows, self.image.segments)
        self.assertEqual(linked[table+8*count:table+8*count+16],
                         pack('<12sBBH', b'tim.exe', 8, 11, 1994))
        # The directory is inside 44D7 but TLINK encodes its relocations
        # relative to _EXEINFO_ at 44F1, one per row in ascending order.
        refs = [(off, para) for off, para in relocation_records(linked)
                if 0x44d70 <= para * 16 + off < 0x45210]
        self.assertEqual(refs, [(4, 0x44d7), (0x88, 0x44d7)] +
                         [(8*i, 0x44f1) for i in range(count)])
        self.assertEqual(check_segment(self.image, linked, 42), (1184, 96))

    def test_overlay_directory_lookups(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        _, table, count = fbov_directory(linked)
        # OVRMAN uses the default filename at 44F1:02F0 and looks up
        # fixups at 44F1:0000. The third reference is the table's own row.
        refs = [(off, para) for off, para in relocation_records(linked)
                if word(linked, base + 16*para + off) == 0x44f1]
        self.assertEqual(refs, [(0x3b, 0x405a), (0x447, 0x405a), (0x178, 0x44f1)])
        manager = base + self.image.segments[29].base
        self.assertEqual(word(linked, manager+0x36), 8 * count)
        self.assertEqual(linked[manager+0x44d:manager+0x455], bytes.fromhex('83e7f8 8b15 268917'))

        # Apply DOS relocation to a private copy of the linked directory.
        # Each original overlay fixup contains a byte offset into this table.
        directory = bytearray(linked[table:table+8*count])
        load = 0x1234
        for off, para in relocation_records(linked):
            if para == 0x44f1:
                pack_into('<H', directory, off, load + word(directory, off))
        targets = set()
        for overlay in self.image.overlays.values():
            for site in overlay.fixups:
                index = word(self.image.data, overlay.offset+site)
                targets.add(index)
                self.assertEqual(word(directory, index), load + self.image.segments[index//8].paragraph)
        self.assertEqual(len(targets), 58)

    def test_misdirected_overlay_directory(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        end, table, count = fbov_directory(linked)
        # The segment itself is unchanged in each case.
        for pointer, rows in [(table+8, count), (table, count-1), (end, count)]:
            with self.subTest(pointer=pointer, rows=rows):
                bad = bytearray(linked)
                pack_into('<II', bad, end+8, pointer, rows)
                for index in (42, 47):
                    with self.assertRaisesRegex(ValueError, 'FBOV directory'):
                        check_segment(self.image, bad, index)

    def test_motion_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(49, CODE)
        self.assertEqual(self.image.segments[48], (0x4521, 0, 1, 0))
        self.assertEqual(check_segment(self.image, linked, 49), (142, 0))
        self.assertEqual(check_overlay(self.image, linked, 49), (10402, 125, 52))
        base = word(linked, 8) * 16
        stub = base + self.image.segments[49].base
        self.assertEqual(unpack_from('<IHHH', linked, stub+4), (0, 10402, 250, 22))
        entries = [word(linked, stub+34+5*i) for i in range(22)]
        # TLINK reports overlay offsets in the map, including idle exports.
        names = self.map_entries(49)
        self.assertEqual(set(entries), names.keys())
        calls = [off for _, seg, off in self.image.calls() if seg == 0x4521]
        self.assertEqual(len(calls), 43)
        self.assertEqual({off: names[entries[(off-32)//5]] for off in calls}, {
            0x20: 'END_RUN', 0x2a: 'RUN_MACHINE', 0x2f: 'GOAL_INDEX',
            0x5c: 'RESOLVE_MOTION', 0x7a: 'LIMIT_VELOCITY', 0x7f: 'UPDATE_PART_FORCES',
            0x84: 'RELATIVE_ACCELERATION', 0x89: 'ENVIRONMENT_FORCES',
        })

        end, _, _ = fbov_directory(linked)
        code = linked[end+16:end+16+10402]
        starts = {m.start() for m in re.finditer(b'\x55\x8b\xec', code)}
        self.assertEqual(starts, set(entries) | {
            0x4ce, 0xfa3, 0xfc0, 0x104b, 0x1092, 0x117b, 0x11ca})
        local = [m.end() + unpack_from('<h', code, m.start()+2)[0]
                 for m in re.finditer(b'\x0e\xe8..', code, re.DOTALL)]
        self.assertEqual(len(local), 54)
        self.assertTrue(set(local) <= starts)
        self.assertEqual(code.count(b'\x90\x0e\xe8'), 21)
        fixups = unpack_from('<125H', linked, end+16+len(code))
        self.assertEqual(fixups, self.image.overlays[49].fixups)
        self.assertTrue(all(code[site-3] == 0x9a for site in fixups))
        self.assertEqual({word(code, site)//8 for site in fixups},
                         {0, 8, 9, 10, 11, 12, 13, 16, 22, 65, 82})

    def test_motion_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('run state', 0x4b5a6, 0x4b5cc)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x458:ds+0x45c], bytes([19, 20, 21, 33]))
        self.assertEqual(linked[ds+0x45c:ds+0x46a], b'PARTSBIN.BMP\0\0')
        self.assertEqual(unpack_from('<9h', linked, ds+0x46a), (0, -1, 0, 1, -1, 0, 1, 0, 0))

    def test_motion_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        end, _, _ = fbov_directory(linked)
        start = end + 16
        for region, offset in [('code', 0), ('code', 10401), ('padding', 10703)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 49 ' + region):
                    check_overlay(self.image, linked, 49)
                linked[start+offset] ^= 1
        # Swapping two fixups preserves every site but changes linker order.
        a = start + 10402
        linked[a:a+4] = linked[a+2:a+4] + linked[a:a+2]
        with self.assertRaisesRegex(ValueError, 'Overlay 49 fixups'):
            check_overlay(self.image, linked, 49)

    def test_dialog_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(50, CODE)
        self.assertEqual(check_segment(self.image, linked, 50), (122, 0))
        self.assertEqual(check_overlay(self.image, linked, 50), (7085, 156, 11))
        stub = word(linked, 8) * 16 + 0x452a0
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (10704, 7085, 312, 18))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        starts = [m.start() for m in re.finditer(b'\x55\x8b\xec', code)]
        self.assertEqual(sorted(entries), starts)
        names = self.map_entries(50)
        self.assertEqual([names[pos] for pos in entries], [
            'LOAD_CONTROL', 'NEAREST_ROOT', 'DIALOG_EVENT', 'SET_DEFAULT_WIDGET',
            'DISABLE_GROUP', 'ENABLE_GROUP', 'RUN_DIALOG', 'SHOW_DIALOG',
            'PAINT_UNDERLAY', 'PAINT_EDITOR', 'PAINT_CONTROL', 'WAIT_DIALOG',
            'CONTROL_TEXT', 'NOTIFY_CONTROL', 'RELEASE_DIALOG_RESOURCES',
            'LOAD_DIALOG_RESOURCES', 'CLEAR_WIDGET_DAMAGE', 'CLOSE_DIALOG'])
        # dispatch_events receives the resident stub address, even when
        # the caller and the callback belong to the same overlay.
        self.assertEqual(unpack_from('<BHBH', code, 0x1b0), (0x68, 50*8, 0x68, 0x2a))
        self.assertEqual(word(linked, stub+0x2a+2), 0x29a)
        fixups = unpack_from('<156H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[50].fixups)
        self.assertEqual(sum(code[site-3] == 0x9a for site in fixups), 139)
        self.assertEqual(sorted(word(code, site)//8 for site in fixups
                                if code[site-3] != 0x9a), [31]*9 + [38]*7 + [50])
        local = [m.end() + unpack_from('<h', code, m.start()+2)[0]
                 for m in re.finditer(b'\x0e\xe8..', code, re.DOTALL)]
        self.assertEqual(local, [0xffc, 0x2ca, 0x2ca, 0x2ca, 0x17a9,
                                 0x2ca, 0x2ca, 0x2ca, 0x117, 0x1821])
        for jump, table, count, first in [(0x67c, 0x75a, 5, 0x650), (0x79e, 0xb8d, 14, 0x764),
                                           (0xc63, 0xff0, 6, 0xba9), (0xc74, 0xfc8, 20, 0xba9)]:
            self.assertEqual(code[jump:jump+5], b'\x2e\xff\xa7' + pack('<H', table))
            targets = unpack_from(f'<{count}H', code, table)
            self.assertTrue(all(first <= dest < table for dest in targets))

    def test_dialog_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('dialog data', 0x4e336, 0x4e3a4)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(unpack_from('<5H', linked, ds+0x31e6), (3, 0x3212, 0x321c, 0, 1))
        self.assertEqual(linked[ds+0x3212:ds+0x3229], b'SYS12.FNT\0' b'10x10NOP.FNT\0')
        self.assertEqual(unpack_from('<3H', linked, ds+0x320c), (65001, 65002, 0))
        self.assertEqual(linked[ds+0x3248:ds+0x3254], b'GENERIC.ITF\0')

    def test_dialog_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 10704
        for region, offset in [('code', 0x1b4), ('code', 0xff0), ('code', 7084),
                               ('fixups', 7085), ('padding', 7407)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 50 ' + region):
                    check_overlay(self.image, linked, 50)
                linked[start+offset] ^= 1

    def test_tooltip_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(51, CODE)
        self.assertEqual(check_segment(self.image, linked, 51), (62, 0))
        self.assertEqual(check_overlay(self.image, linked, 51), (2145, 48, 15))
        stub = word(linked, 8) * 16 + 0x45320
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (18112, 2145, 96, 6))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(sorted(entries), [m.start() for m in re.finditer(b'\x55\x8b\xec', code)])
        names = self.map_entries(51)
        self.assertEqual([names[pos] for pos in entries], [
            'SHOW_TOOLTIPS', 'DRAW_TOOLTIP', 'RESET_TOOLTIP',
            'UPDATE_TOOLTIP', 'RELEASE_TOOLTIPS', 'LOAD_TOOLTIPS'])
        # -Y makes BCC store the two stub pointers in the far widget.
        # Each pair of stores writes the segment before the offset.
        for site, field, slot in [(0xd8, 0x1bc, 0x25), (0xe8, 0x1c0, 0x2f)]:
            self.assertEqual(unpack_from('<HH', code, site-2), (field+2, 51*8))
            self.assertEqual(unpack_from('<HH', code, site+5), (field, slot))
        fixups = unpack_from('<48H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[51].fixups)
        self.assertEqual({p: word(code, p)//8 for p in fixups if code[p-3] != 0x9a},
                         {0xc6: 31, 0xd8: 51, 0xe8: 51, 0x106: 31, 0x114: 31, 0x15d: 31})
        # Failed allocation calls the local release routine directly.
        self.assertEqual(code[0x66:0x69], b'\x90\x0e\xe8')
        self.assertEqual(0x6b + unpack_from('<h', code, 0x69)[0], entries[4])

    def test_tooltip_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('tooltip data', 0x4e3a4, 0x4e3de)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x3254:ds+0x328e],
                         b'DESCRIPT.FNT\0DESCRIPT.BMP\0DESCRIPT.RES\0DESCRIPT\0DESCRIPT\0\0')
        symbols = self.map_entries(83)
        for pos, name in [(0x7380, 'TIP_BOX'), (0x7398, 'TIP_SAMPLE'), (0x73b0, 'TIP_TICKS'),
                          (0x73bc, 'TIP_TARGET'), (0x73d4, 'TIP_PIXELS')]:
            self.assertEqual(symbols[pos], name)

    def test_tooltip_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 18112
        for region, offset in [('code', 0xdf), ('code', 0xef), ('code', 2144),
                               ('fixups', 2145), ('padding', 2255)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 51 ' + region):
                    check_overlay(self.image, linked, 51)
                linked[start+offset] ^= 1

    def test_menu_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(52, CODE)
        self.assertEqual(check_segment(self.image, linked, 52), (57, 0))
        self.assertEqual(check_overlay(self.image, linked, 52), (1714, 107, 8))
        stub = word(linked, 8) * 16 + 0x45360
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (20368, 1714, 214, 5))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(sorted(entries), [m.start() for m in re.finditer(b'\x55\x8b\xec', code)])
        names = self.map_entries(52)
        self.assertEqual([names[pos] for pos in entries], [
            'MENU_BACKGROUND', 'DRAW_MENU_HELP', 'TRACK_MENU_HELP', 'MENU_EVENT', 'SHOW_MENU'])
        # bind_widget and run_dialog receive resident pointers. The call
        # after teardown reaches the same event handler inside the overlay.
        for pos, slot in [(0x70, 0x25), (0x76, 0x2a), (0x88, 0x20), (0xd9, 0x2f)]:
            self.assertEqual(unpack_from('<BHBH', code, pos), (0x68, 52*8, 0x68, slot))
        self.assertEqual(code[0x113:0x116], b'\x90\x0e\xe8')
        self.assertEqual(0x118 + unpack_from('<h', code, 0x116)[0], entries[3])
        fixups = unpack_from('<107H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[52].fixups)
        self.assertEqual({p: word(code, p)//8 for p in fixups if code[p-3] != 0x9a},
                         {0x71: 52, 0x77: 52, 0x89: 52, 0xda: 52, 0x617: 31, 0x637: 31, 0x675: 31})
        # Switch tables for deferred choices 26010–26013 and buttons 16013–16016.
        self.assertEqual(unpack_from('<4H', code, 0x4f6), (0x331, 0x2f0, 0x395, 0x496))
        self.assertEqual(unpack_from('<4H', code, 0x4fe), (0x2a5, 0x244, 0x2a5, 0x1fe))

    def test_menu_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('menu data', 0x4e3de, 0x4e41a)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(unpack_from('<10H', linked, ds+0x328e),
                         (16018, 16016, 16008, 16010, 16011, 16012, 16013, 16014, 16015, 0))
        self.assertEqual(linked[ds+0x32a2:ds+0x32ca],
                         b'MAINMENU.ITF\0MAINBUTN.BMP\0SIGNIN.RES\0wb\0')
        symbols = self.map_entries(83)
        self.assertEqual(symbols[0x73dc], 'MENU_RESULT')
        self.assertEqual(symbols[0x73de], 'MENU_DESCRIPTION')

    def test_menu_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 20368
        for region, offset in [('code', 0x74), ('code', 0x4fe), ('code', 1713),
                               ('fixups', 1714), ('padding', 1935)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 52 ' + region):
                    check_overlay(self.image, linked, 52)
                linked[start+offset] ^= 1

    def test_parts_bin_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(53, CODE)
        self.assertEqual(check_segment(self.image, linked, 53), (97, 0))
        self.assertEqual(check_overlay(self.image, linked, 53), (4724, 142, 32))
        stub = word(linked, 8) * 16 + 0x453a0
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (22304, 4724, 284, 13))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(sorted(entries), [m.start() for m in re.finditer(b'\x55\x8b\xec', code)])
        names = self.map_entries(53)
        self.assertEqual([names[pos] for pos in entries], [
            'DRAW_BIN', 'BIN_INPUT', 'EARLIER_TYPE', 'PART_ICON', 'BIN_SHORTCUT',
            'CAN_PICK_FROM_BIN', 'REMEMBER_BIN_PICK', 'COMMIT_BIN_PICK', 'BIN_EVENT',
            'RESET_VIEW', 'CONFIGURE_BIN', 'CLOSE_BIN', 'OPEN_BIN'])
        fixups = unpack_from('<142H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[53].fixups)
        # Two callbacks point into the resident stub. Eight other non-call
        # fixups address the inventory order and visible slots in 422B.
        self.assertEqual({p: word(code, p)//8 for p in fixups if code[p-3] != 0x9a},
                         {0x50: 53, 0x73: 53, 0x163: 31, 0x92c: 31, 0x953: 31,
                          0xae8: 31, 0xb4f: 31, 0xb8d: 31, 0xc3f: 31, 0xf21: 31})
        self.assertEqual((word(code, 0x53), word(code, 0x79)), (0x25, 0x20))
        # Modes 0–8, controls 11001–11013 and the L/S/Z shortcut aliases.
        self.assertEqual(unpack_from('<9H', code, 0x32e),
                         (0x212, 0x22e, 0x250, 0x2f7, 0x2bd, 0x2f7, 0x2d8, 0x2f7, 0x22e))
        self.assertEqual(unpack_from('<13H', code, 0x89a),
                         (0x366, 0x36c, 0x49e, 0x473, 0x85d, 0x896, 0x817,
                          0x85d, 0x37d, 0x495, 0x37d, 0x7d9, 0x85d))
        shortcuts = unpack_from('<26H', code, 0x1240)
        self.assertEqual([shortcuts[ord(k)-ord('A')] for k in 'LSZ'], [0x11b0]*3)
        for pos in (0x85b, 0x86f, 0x88a):
            self.assertEqual(code[pos], 0xeb)
            self.assertEqual(pos + 2 + unpack_from('<b', code, pos+1)[0], 0x80e)

    def test_parts_bin_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('parts bin data', 0x4e41a, 0x4e46a)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(unpack_from('<Bh', linked, ds+0x32ca), (5, -1))
        self.assertEqual(unpack_from('<10H', linked, ds+0x32cd),
                         (11003, 11004, 11005, 11007, 11008, 11010, 11009, 11011, 11012, 11013))
        self.assertEqual(unpack_from('<14H', linked, ds+0x32e1),
                         (11003, 11004, 11013, 11012, 11008, 11007, 11005,
                          11015, 11010, 11001, 11002, 11011, 11009, 0))
        self.assertEqual(linked[ds+0x32fd:ds+0x331a], b'PARTSBIN.ITF\0%d\0icons%d.bmp\0\0')

    def test_parts_bin_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 22304
        for region, offset in [('code', 0x53), ('code', 0x85b), ('code', 0x1240),
                               ('code', 4723), ('fixups', 4724), ('padding', 5039)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 53 ' + region):
                    check_overlay(self.image, linked, 53)
                linked[start+offset] ^= 1

    def test_panel_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(54, CODE)
        self.assertEqual(check_segment(self.image, linked, 54), (67, 0))
        self.assertEqual(check_overlay(self.image, linked, 54), (2433, 112, 15))
        stub = word(linked, 8) * 16 + 0x45410
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (27344, 2433, 224, 7))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(sorted(entries), [m.start() for m in re.finditer(b'\x55\x8b\xec', code)])
        names = self.map_entries(54)
        self.assertEqual([names[pos] for pos in entries], [
            'CLOSE_PANEL', 'UNLOCK_PARTS', 'LOCK_PARTS', 'SET_PANEL_TOGGLE',
            'PANEL_EVENT', 'HIDE_PANEL', 'SHOW_PANEL'])
        fixups = unpack_from('<112H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[54].fixups)
        self.assertTrue(all(code[p-3] == 0x9a for p in fixups))
        # Dispatch 10002–10012. The unused ID 10007 returns immediately.
        self.assertEqual(unpack_from('<11H', code, 0x700),
                         (0x303, 0x3fe, 0x44d, 0x49c, 0x53d, 0x6fc,
                          0x552, 0x69f, 0x5a1, 0x5e4, 0x6b2))
        # TLINK relaxes four forward calls to set_panel_toggle.
        for pos in (0x236, 0x4f8, 0x6dc, 0x6ea):
            self.assertEqual(code[pos:pos+3], b'\x90\x0e\xe8')
            self.assertEqual(pos + 5 + unpack_from('<h', code, pos+3)[0], entries[3])

    def test_panel_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('control panel data', 0x4e46a, 0x4e4a6)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual(symbols[0x331a], 'MENU_EDIT')
        self.assertEqual(symbols[0x331c], 'PANEL_CONTROLS')
        self.assertEqual(symbols[0x7400], 'PANEL_GROUP')
        self.assertEqual(word(linked, ds+0x331a), 1)
        self.assertEqual(unpack_from('<10H', linked, ds+0x331c),
                         (10008, 10011, 10006, 10005, 10004, 10003, 10002, 10009, 10010, 10012))
        self.assertEqual(unpack_from('<11H', linked, ds+0x3330),
                         (10002, 10003, 10004, 10005, 10006, 10008, 10010, 10009, 10011, 10012, 0))
        self.assertEqual(word(linked, ds+0x3346), 0)
        self.assertEqual(linked[ds+0x3348:ds+0x3356], b'CNTRLPNL.ITF\0\0')

    def test_panel_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 27344
        for region, offset in [('code', 0x236), ('code', 0x700), ('code', 2432),
                               ('fixups', 2433), ('padding', 2671)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 54 ' + region):
                    check_overlay(self.image, linked, 54)
                linked[start+offset] ^= 1

    def test_file_dialog_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(55, CODE)
        self.assertEqual(check_segment(self.image, linked, 55), (117, 0))
        self.assertEqual(check_overlay(self.image, linked, 55), (8263, 297, 71))
        stub = word(linked, 8) * 16 + 0x45460
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (30016, 8263, 594, 17))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(sorted(entries), [m.start() for m in re.finditer(b'\x55\x8b\xec', code)])
        names = self.map_entries(55)
        self.assertEqual([names[pos] for pos in entries], [
            'CREATE_FOLDER', 'FILE_SPEC', 'FILE_ERROR', 'CENTER_FILE_BOX',
            'SAVE_SELECTION', 'LOAD_SELECTION', 'BROWSE_FOLDER', 'DRAW_FILE_PATH',
            'DRAW_FILES', 'FILE_INPUT', 'LIST_LEVELS', 'FILE_EVENT', 'RESIZE_FILE_BOX',
            'CLOSE_FILE_BOX', 'OPEN_FILE_BOX', 'SUGGEST_FILENAME', 'FILE_DIALOG'])
        fixups = unpack_from('<297H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[55].fixups)
        refs = [p for p in fixups if code[p-3] != 0x9a]
        self.assertEqual(len(refs), 33)
        self.assertEqual(sum(word(code, p) == 31*8 for p in refs), 27)
        # dispatch_events and the two lists use the resident callback slots.
        self.assertEqual({p: word(code, p+3) for p in refs if word(code, p) == 55*8},
                         {0x156: 0x57, 0x1c9: 0x48, 0x1cf: 0x4d,
                          0x9f3: 0x48, 0x9f9: 0x4d, 0xa07: 0x43})
        # Drive types 1–8 and the two independent page-up resets.
        self.assertEqual(unpack_from('<8H', code, 0x110d),
                         (0xcc9, 0xcc4, 0xcd8, 0xcd3, 0xcd8, 0xcd8, 0xcd8, 0xcce))
        for pos in (0x81d, 0xa5f):
            self.assertEqual(code[pos:pos+6], b'\xc7\x06\xb5\x74\0\0')

    def test_file_dialog_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('file dialog data', 0x4e4a6, 0x4e61c)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual(symbols[0x3356], 'REQUEST_FILE')
        self.assertEqual(symbols[0x3361], 'BIN_BUTTONS')
        self.assertEqual(symbols[0x74b5], 'FIRST_ROW')
        self.assertEqual(linked[ds+0x3356:ds+0x3361], b'DOSREQ.RES\0')
        self.assertEqual(unpack_from('<7H', linked, ds+0x3361),
                         (26017, 26013, 26014, 26015, 26016, 26018, 26019))
        self.assertEqual(unpack_from('<11H', linked, ds+0x336f),
                         (13028, 13026, 13024, 13023, 13002, 13013, 13012, 13004, 13019, 13018, 0))
        self.assertEqual(linked[ds+0x3405:ds+0x3443],
                         b'wb\0DOSBOX.ITF\x0010X10NOP.FNT\0\\\0DOSDIR.ITF\0DOSBIN.ITF\0DOSADV.ITF\0')
        self.assertEqual(linked[ds+0x34b2:ds+0x34cc], b'HOME\0HOME%04d.TIM\0rb\0\\\0\\\0\0')

    def test_file_dialog_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 30016
        for region, offset in [('code', 0x156), ('code', 0x81d), ('code', 0x110d),
                               ('code', 8262), ('fixups', 8263), ('padding', 8927)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 55 ' + region):
                    check_overlay(self.image, linked, 55)
                linked[start+offset] ^= 1

    def test_music_box_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(56, CODE)
        self.assertEqual(check_segment(self.image, linked, 56), (57, 0))
        self.assertEqual(check_overlay(self.image, linked, 56), (1741, 69, 9))
        stub = word(linked, 8) * 16 + 0x454e0
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (38944, 1741, 138, 5))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(sorted(entries), [m.start() for m in re.finditer(b'\x55\x8b\xec', code)])
        names = self.map_entries(56)
        self.assertEqual([names[pos] for pos in entries], [
            'UPDATE_VOLUME_BAR', 'INIT_SOUND_TOGGLE', 'DRAW_SOUND_NAME',
            'MUSIC_EVENT', 'SHOW_MUSIC_BOX'])
        fixups = unpack_from('<69H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[56].fixups)
        # Both labels, the volume bar and the event loop use resident callbacks.
        self.assertEqual({p: unpack_from('<HBH', code, p) for p in fixups if code[p-3] != 0x9a},
                         {0x66: (56*8, 0x68, 0x2a), 0x78: (56*8, 0x68, 0x2a),
                          0x8e: (56*8, 0x68, 0x20), 0x21b: (56*8, 0x68, 0x2f)})
        # Direct initialization calls stay inside the loaded overlay.
        for pos, entry in [(0xd2, entries[1]), (0xdc, entries[1]), (0xf3, entries[0])]:
            self.assertEqual(code[pos-2:pos+1], b'\x90\x0e\xe8')
            self.assertEqual(pos + 3 + unpack_from('<h', code, pos+1)[0], entry)
        self.assertEqual(unpack_from('<9H', code, 0x578),
                         (0x3e6, 0x3c1, 0x3ee, 0x3ee, 0x574, 0x574, 0x574, 0x462, 0x48f))

    def test_music_box_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('music box data', 0x4e61c, 0x4e66a)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual(symbols[0x34cc], 'VOLUME_STEPS')
        self.assertEqual(symbols[0x74ea], 'SOUND_LABEL')
        self.assertEqual(symbols[0x7502], 'MUSIC_DONE')
        self.assertEqual(unpack_from('<7B', linked, ds+0x34cc), (0, 3, 5, 8, 10, 13, 15))
        self.assertEqual(unpack_from('<13H', linked, ds+0x34d3),
                         (15003, 15004, 15005, 15002, 15020, 15011, 15010,
                          15009, 15019, 15017, 15015, 15014, 0))
        self.assertEqual(linked[ds+0x34ed:ds+0x351a],
                         b'MUSICBOX.ITF\0MUSIC2.RES\0MUSIC.RES\0SOUND.RES\0\0')

    def test_music_box_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 38944
        for region, offset in [('code', 0x66), ('code', 0x578), ('code', 1740),
                               ('fixups', 1741), ('padding', 1887)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 56 ' + region):
                    check_overlay(self.image, linked, 56)
                linked[start+offset] ^= 1

    def test_puzzle_solved_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(57, CODE)
        self.assertEqual(check_segment(self.image, linked, 57), (42, 0))
        self.assertEqual(check_overlay(self.image, linked, 57), (341, 13, 17))
        stub = word(linked, 8) * 16 + 0x45520
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (40832, 341, 26, 2))
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(entries, [0xeb, 0])
        names = self.map_entries(57)
        self.assertEqual([names[pos] for pos in entries], ['SOLVED_EVENT', 'SHOW_PUZZLE_SOLVED'])
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        fixups = unpack_from('<13H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[57].fixups)
        # run_dialog receives the resident event stub and the result word.
        self.assertEqual([p for p in fixups if code[p-3] != 0x9a], [0xb3])
        self.assertEqual(unpack_from('<BHBHBH', code, 0xb2),
                         (0x68, 57*8, 0x68, 0x20, 0x68, 0x7516))
        # The second dispatch adds 10000 and calls the same handler locally.
        self.assertEqual(code[0xc0:0xca], b'\xa1\x16\x75\x05\x10\x27\x50\x90\x0e\xe8')
        self.assertEqual(0xcc + unpack_from('<h', code, 0xca)[0], entries[0])

    def test_puzzle_solved_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('puzzle solved data', 0x4e66a, 0x4e680)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(self.map_entries(83)[0x7516], 'SOLVED_RESULT')
        self.assertEqual(unpack_from('<4H', linked, ds+0x351a), (17004, 17003, 17002, 0))
        self.assertEqual(linked[ds+0x3522:ds+0x3530], b'PUZZSOLV.ITF\0\0')

    def test_puzzle_solved_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 40832
        for region, offset in [('code', 0xb3), ('code', 0xca), ('code', 340),
                               ('fixups', 341), ('padding', 383)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 57 ' + region):
                    check_overlay(self.image, linked, 57)
                linked[start+offset] ^= 1

    def test_gravity_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(58, CODE)
        self.assertEqual(check_segment(self.image, linked, 58), (52, 0))
        self.assertEqual(check_overlay(self.image, linked, 58), (1163, 40, 5))
        stub = word(linked, 8) * 16 + 0x45550
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (41216, 1163, 80, 4))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(entries, [0x416, 0x225, 0x172, 0])
        names = self.map_entries(58)
        self.assertEqual([names[pos] for pos in entries], [
            'DRAW_SWATCH', 'GRAVITY_SLIDER', 'GRAVITY_EVENT', 'SHOW_GRAVITY_BOX'])
        fixups = unpack_from('<40H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[58].fixups)
        # Each track and knob uses the same resident slider callback.
        callbacks = {p: unpack_from('<HBH', code, p) for p in fixups if code[p-3] != 0x9a}
        slider = (58*8, 0x68, 0x25)
        self.assertEqual(callbacks, {
            0x43: slider, 0x55: slider, 0x67: slider, 0x79: slider,
            0xab: (58*8, 0x68, 0x20), 0x10b: (58*8, 0x68, 0x2a)})
        for pos in (0xe2, 0xf9):
            self.assertEqual(code[pos:pos+3], b'\x90\x0e\xe8')
            self.assertEqual(pos + 5 + unpack_from('<h', code, pos+3)[0], entries[1])
        self.assertEqual(unpack_from('<4H', code, 0x40e), (0x2a5, 0x291, 0x2a5, 0x291))
        # Unsigned division places the knob. Signed division reads it back.
        self.assertEqual([unpack_from('<HH', code, p-2) for p in (0x315, 0x3eb)],
                         [(0x18f7, 0), (0x18f0, 0)])

    def test_gravity_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('gravity data', 0x4e680, 0x4e69c)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual(symbols[0x3530], 'NEW_COLOR')
        self.assertEqual([symbols[p] for p in (0x6a43, 0x6a45)], ['AIR_DENSITY', 'GRAVITY'])
        self.assertEqual([symbols[p] for p in range(0x7518, 0x7520, 2)],
                         ['SLIDER_OFFSET', 'GRAVITY_DONE', 'NEW_GRAVITY', 'NEW_DENSITY'])
        self.assertEqual(unpack_from('<8H', linked, ds+0x3530),
                         (11, 18013, 18012, 18010, 18007, 18006, 18005, 0))
        self.assertEqual(linked[ds+0x3540:ds+0x354c], b'GRAVITY.ITF\0')

    def test_gravity_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 41216
        for region, offset in [('code', 0x43), ('code', 0x40e), ('code', 1162),
                               ('fixups', 1163), ('padding', 1247)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 58 ' + region):
                    check_overlay(self.image, linked, 58)
                linked[start+offset] ^= 1

    def test_part_info_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(59, CODE)
        self.assertEqual(check_segment(self.image, linked, 59), (52, 0))
        self.assertEqual(check_overlay(self.image, linked, 59), (965, 41, 9))
        stub = word(linked, 8) * 16 + 0x45590
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (42464, 965, 82, 4))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(entries, [0x36a, 0x309, 0x292, 0])
        names = self.map_entries(59)
        self.assertEqual([names[pos] for pos in entries], [
            'UPDATE_INFO_PREVIEW', 'DRAW_INFO_PREVIEW', 'INFO_EVENT', 'SHOW_PART_INFO'])
        fixups = unpack_from('<41H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[59].fixups)
        # bind_widget takes two callbacks. dispatch_events takes the third.
        self.assertEqual({p: unpack_from('<HBH', code, p) for p in fixups if code[p-3] != 0x9a},
                         {0x14f: (59*8, 0x68, 0x25), 0x155: (59*8, 0x68, 0x20),
                          0x225: (59*8, 0x68, 0x2a)})
        # Frame zero supplies the preview bounds. The update callback checks frame_end.
        self.assertEqual([unpack_from('<HH', code, p-2) for p in (0x9f, 0x35e, 0x396)],
                         [(0x3ec, 21*8), (0x1dd, 21*8), (0x309, 21*8)])

    def test_part_info_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('part info data', 0x4e69c, 0x4e6c2)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual([symbols[p] for p in range(0x7370, 0x7378, 2)],
                         ['SCROLL_WIDGET', 'SCROLL_LINES', 'VISIBLE_LINES', 'TOTAL_LINES'])
        self.assertEqual([symbols[p] for p in (0x7520, 0x7522, 0x7540)],
                         ['INFO_STEP', 'INFO_TITLE', 'DESCRIPTION_INDEX'])
        self.assertEqual([symbols[p] for p in range(0x7542, 0x754e, 2)],
                         ['INFO_DONE', 'INFO_ANIM', 'INFO_X', 'INFO_Y', 'INFO_FRAME', 'INFO_WAIT'])
        self.assertEqual(unpack_from('<4H', linked, ds+0x354c), (22013, 22012, 22005, 0))
        self.assertEqual(linked[ds+0x3554:ds+0x3572], b'INFO.ITF\0INFO.RES\0INFO%d.ANM\0\0')

    def test_part_info_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 42464
        for region, offset in [('code', 0x14f), ('code', 0x225), ('code', 964),
                               ('fixups', 965), ('padding', 1055)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 59 ' + region):
                    check_overlay(self.image, linked, 59)
                linked[start+offset] ^= 1

    def test_help_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(60, CODE)
        self.assertEqual(check_segment(self.image, linked, 60), (92, 0))
        self.assertEqual(check_overlay(self.image, linked, 60), (4743, 180, 33))
        stub = word(linked, 8) * 16 + 0x455d0
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (43520, 4743, 360, 12))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(entries, [
            0x11f7, 0x11a7, 0xf56, 0xd95, 0xd15, 0xb3f, 0xcae, 0xa15, 0x294, 0, 0x17, 0x23])
        names = self.map_entries(60)
        self.assertEqual([names[pos] for pos in entries], [
            'SAVE_TUTORIAL', 'COUNT_HELP_PARTS', 'TUTORIAL_TEXT', 'CHECK_HELP_TARGET',
            'FIND_HELP_TOPIC', 'PICK_HELP_TOPIC', 'SET_HELP_TOPIC', 'SETUP_HELP',
            'HELP_EVENT', 'RESET_TUTORIAL', 'MARK_TUTORIAL_STEP', 'SHOW_HELP'])
        fixups = unpack_from('<180H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[60].fixups)
        self.assertEqual({p: unpack_from('<HBH', code, p) for p in fixups if code[p-3] != 0x9a},
                         {0x152: (60*8, 0x68, 0x48)})
        # Forward calls to setup_help have a leading NOP. The nested call back
        # to show_help uses the shorter PUSH CS / CALL NEAR sequence.
        for pos in (0xf7, 0x33b, 0x407, 0x624, 0x8f3):
            self.assertEqual(code[pos:pos+3], b'\x90\x0e\xe8')
            self.assertEqual(pos + 5 + unpack_from('<h', code, pos+3)[0], entries[7])
        self.assertEqual(code[0xc52:0xc54], b'\x0e\xe8')
        self.assertEqual(0xc56 + unpack_from('<h', code, 0xc54)[0], entries[11])
        # The fifth control does nothing. Its slot still points to the epilogue.
        self.assertEqual(unpack_from('<5H', code, 0xa0b), (0x8fe, 0x396, 0x6cd, 0x2fa, 0x9e7))
        for table, default, targets in [
                (0x9eb, 0x9e7, (0x3dd, 0x3f0, 0x426, 0x479, 0x4dd)),
                (0x1187, 0x1146, (0x1092, 0x109b, 0x10a1, 0x10b8, 0x10c7))]:
            steps = dict(zip((1, 2, 4, 8, 16), targets))
            self.assertEqual(unpack_from('<16H', code, table),
                             tuple(steps.get(i, default) for i in range(1, 17)))

    def test_help_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('help data', 0x4e6c2, 0x4e722)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual([symbols[p] for p in range(0x3572, 0x3588, 2)], [
            'TUTORIAL_ACTIONS', 'TUTORIAL_PASSED', 'TUTORIAL_TRIED', 'HELP_RESULT',
            'HELP_ACTION', 'HELP_DONE', 'HELP_TOPIC', 'SAVED_GROUP', 'HELP_GROUP',
            'HELP_DEPTH', 'TUTORIAL_STARTED'])
        self.assertEqual([symbols[p] for p in (0x754e, 0x7550, 0x756e, 0x780c, 0x780e, 0x7810)],
                         ['HELP_STEP', 'HELP_NAME', 'HELP_TEXT', 'HELP_DONE_X',
                          'HELP_PICK_X', 'HELP_VOICE'])
        self.assertEqual(linked[ds+0x3572:ds+0x3588], bytes(22))
        self.assertEqual(unpack_from('<9H', linked, ds+0x3588),
                         (23121, 23112, 23115, 23113, 23119, 23120, 23118, 23111, 0))
        self.assertEqual(linked[ds+0x359a:ds+0x35d2],
                         b'HELP.ITF\0PROFESOR.RES\0HELP.RES\0HELP.RES\0PUZB%04d.TIM\0rb\0')

    def test_help_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 43520
        for region, offset in [('code', 0x152), ('code', 0xa13), ('code', 4742),
                               ('fixups', 4743), ('padding', 5135)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 60 ' + region):
                    check_overlay(self.image, linked, 60)
                linked[start+offset] ^= 1

    def test_programmable_part_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(61, CODE)
        self.assertEqual(check_segment(self.image, linked, 61), (67, 0))
        self.assertEqual(check_overlay(self.image, linked, 61), (4104, 100, 32))
        stub = word(linked, 8) * 16 + 0x45630
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (48656, 4104, 200, 7))
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(entries, [0xcfa, 0xa10, 0x8ff, 0x804, 0x514, 0x227, 0])
        names = self.map_entries(61)
        self.assertEqual([names[pos] for pos in entries], [
            'CHOICE_SLIDER', 'DRAW_CHOICE', 'UPDATE_CHOICE', 'APPLY_CHOICE',
            'INIT_CHOICES', 'PROGRAM_EVENT', 'PROGRAM_PART'])
        fixups = unpack_from('<100H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[61].fixups)
        # Two callbacks for the preview, ten slider bindings and one dialog callback.
        refs = {p: word(code, p) for p in fixups if code[p-3] != 0x9a}
        callbacks = {p: word(code, p+3) for p, seg in refs.items() if seg == 61*8}
        self.assertEqual(sorted(callbacks.values()), [0x20]*10 + [0x25, 0x2a, 0x39])
        self.assertEqual([callbacks[p] for p in (0x94, 0x9a, 0x1bc)], [0x25, 0x2a, 0x39])
        # All other non-call fixups refer to the choices and text box in 422B.
        self.assertEqual({p: seg for p, seg in refs.items() if p not in callbacks},
                         dict.fromkeys((0x329, 0x35a, 0x526, 0x54e, 0x8a2, 0x8bc, 0x919,
                                        0xad0, 0xae9, 0xb2a, 0xb62), 31*8))
        for pos in (0x79e, 0x7b5, 0x7cc, 0x7e3, 0x7fa):
            self.assertEqual(code[pos-2:pos+1], b'\x90\x0e\xe8')
            self.assertEqual(pos + 3 + unpack_from('<h', code, pos+1)[0], entries[0])
        self.assertEqual(unpack_from('<12H', code, 0xff0),
                         (0xda5,) + (0xdbe,)*6 + (0xda5, 0xdbe, 0xdbe, 0xd91, 0xd91))

    def test_programmable_part_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('programmable part data', 0x4e722, 0x4e86a)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual([symbols[p] for p in (0x35d2, 0x35fe, 0x366c, 0x3682, 0x3698, 0x36ae)],
                         ['CHOICE_COLORS', 'CHOICE_CHARS', 'FRICTION_STEPS', 'BOUNCE_STEPS',
                          'DENSITY_STEPS', 'MASS_STEPS'])
        self.assertEqual(symbols[0x7830], 'CHOICE_PART')
        self.assertEqual(len(set(linked[ds+0x35d2:ds+0x35fe])), 44)
        self.assertEqual(linked.index(0, ds+0x35fe), ds+0x366b)
        for pos, bounds in [(0x366c, (0, 128)), (0x3682, (0, 396)),
                            (0x3698, (1, 11000)), (0x36ae, (1, 28000))]:
            steps = unpack_from('<11H', linked, ds+pos)
            self.assertEqual((steps[0], steps[-1]), bounds)
            self.assertTrue(all(a < b for a, b in zip(steps, steps[1:])))
        self.assertEqual(unpack_from('<15H', linked, ds+0x36c4),
                         (24004, 24002, 24003, 24056, 24057, 24047, 24048, 24038,
                          24039, 24075, 24078, 24067, 24068, 24079, 0))
        self.assertEqual(linked[ds+0x36e2:ds+0x371a],
                         b'PROG%d.ITF\0PROGPART.ANM\0RMN8_40.FNT\0PROGPART.RES\0%d\0%c\0\0')

    def test_programmable_part_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 48656
        for region, offset in [('code', 0x1bc), ('code', 0xad0), ('code', 4103),
                               ('fixups', 4104), ('padding', 4335)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 61 ' + region):
                    check_overlay(self.image, linked, 61)
                linked[start+offset] ^= 1

    def test_hint_lock_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(62, CODE)
        self.assertEqual(check_segment(self.image, linked, 62), (42, 0))
        self.assertEqual(check_overlay(self.image, linked, 62), (284, 16, 4))
        stub = word(linked, 8) * 16 + 0x45680
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (52992, 284, 32, 2))
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(entries, [0x95, 0])
        names = self.map_entries(62)
        self.assertEqual([names[pos] for pos in entries], ['HINT_LOCK_EVENT', 'SHOW_HINT_LOCK_BOX'])
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        fixups = unpack_from('<16H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[62].fixups)
        # run_dialog gets the resident stub. After unloading, dispatch locally.
        self.assertEqual([p for p in fixups if code[p-3] != 0x9a], [0x6a])
        self.assertEqual(unpack_from('<BHBHBH', code, 0x69),
                         (0x68, 62*8, 0x68, 0x20, 0x68, 0x371a))
        self.assertEqual(code[0x82:0x8c], b'\xa1\x1a\x37\x05\x10\x27\x50\x90\x0e\xe8')
        self.assertEqual(0x8e + unpack_from('<h', code, 0x8c)[0], entries[0])
        # All four buttons save their ID. Only three deferred choices act on it.
        self.assertEqual(unpack_from('<4H', code, 0x114), (0xcf,)*4)
        self.assertEqual([unpack_from('<HH', code, p-2) for p in (0xe1, 0xf4, 0x10f)],
                         [(0x2a, 54*8), (0x25, 54*8), (0x70, 65*8)])

    def test_hint_lock_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('hint and lock data', 0x4e86a, 0x4e882)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        names = self.map_entries(83)
        self.assertEqual(names[0x371a], 'HTLOCK_RESULT')
        self.assertEqual(names[0x783a], 'HTLOCK_GROUP')
        self.assertEqual(unpack_from('<6H', linked, ds+0x371a), (0, 31007, 31004, 31005, 31006, 0))
        self.assertEqual(linked[ds+0x3726:ds+0x3732], b'HTLOCK.ITF\0\0')

    def test_hint_lock_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 52992
        for region, offset in [('code', 0x6a), ('code', 0x8c), ('code', 283),
                               ('fixups', 284), ('padding', 319)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 62 ' + region):
                    check_overlay(self.image, linked, 62)
                linked[start+offset] ^= 1

    def test_professor_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(63, CODE)
        self.assertEqual(check_segment(self.image, linked, 63), (77, 0))
        self.assertEqual(check_overlay(self.image, linked, 63), (2653, 85, 25))
        stub = word(linked, 8) * 16 + 0x456b0
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (53312, 2653, 170, 9))
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(entries, [0x857, 0x640, 0x319, 0x1fa, 0x7ee, 0x772, 0x1e0, 0x12a, 0])
        names = self.map_entries(63)
        self.assertEqual([names[pos] for pos in entries], [
            'LOAD_VOICE', 'FINISH_VOICE', 'PROFESSOR_EVENT', 'DRAW_PROFESSOR',
            'STOP_PROFESSOR', 'PLAY_VOICE', 'PROFESSOR_LOADED', 'CLOSE_PROFESSOR',
            'OPEN_PROFESSOR'])
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        fixups = unpack_from('<85H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[63].fixups)
        # The widget stores the resident draw and event pointers.
        self.assertEqual([p for p in fixups if code[p-3] != 0x9a], [0x105, 0xf9])
        for pos, field, slot in [(0xf9, 0x1c, 0x2f), (0x105, 0x20, 0x2a)]:
            self.assertEqual(unpack_from('<H3xBH', code, pos), (63*8, field, slot))
        # Direct calls within the overlay bypass the stubs.
        for slot, calls in [(0, (0xc5, 0x3ad, 0x67d, 0x780)), (1, (0x4d3, 0x500)),
                            (2, (0x120, 0x286)), (5, (0x3f3, 0x6bd))]:
            for pos in calls:
                self.assertEqual(code[pos-2:pos+1], b'\x90\x0e\xe8')
                self.assertEqual(pos + 3 + unpack_from('<h', code, pos+1)[0], entries[slot])

    def test_professor_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('professor data', 0x4e882, 0x4e9ba)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual([symbols[p] for p in (0x3732, 0x3734, 0x3736, 0x374c, 0x376c, 0x3786)],
                         ['ELAPSED_TICKS', 'HAS_VOICE', 'SPEECH_TAGS', 'MOUTH_TAGS',
                          'IDLE_TAGS', 'VOICE_NAMES'])
        self.assertEqual(unpack_from('<HH', linked, ds+0x3732), (0xffff, 1))
        self.assertEqual(unpack_from('<11H', linked, ds+0x3736),
                         (5, 25, 7, 10, 49, 52, 55, 70, 60, 61, 172))
        self.assertEqual(unpack_from('<16H', linked, ds+0x374c),
                         (27, 34, 30, 33, 35, 37, 26, 31, 38, 28, 40, 39, 29, 36, 32, 27))
        self.assertEqual(unpack_from('<13H', linked, ds+0x376c),
                         (32, 32, 33, 34, 31, 15, 19, 30, 22, 23, 25, 26, 27))
        files = unpack_from('<23H', linked, ds+0x3786)
        self.assertEqual(files[:8] + files[19:], (0,)*12)
        self.assertEqual([linked[ds+p:ds+0x3824].split(b'\0')[0] for p in files[8:19]],
                         [b'PROFESOR.VOC', b'HELP.VOC', b'GOALS.VOC'] +
                         [f'HINT{i}.VOC'.encode() for i in range(1, 9)])
        self.assertEqual(linked[ds+0x3824:ds+0x386a],
                         b'PROFAMBT.ANM\0PROFSPCH.ANM\0PROFESR1.BMP\0PROFESR2.BMP\0'
                         b'PROFESR3.BMP\0\0rb\0\0')

    def test_professor_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 53312
        for region, offset in [('code', 0xf9), ('code', 0x105), ('code', 2652),
                               ('fixups', 2653), ('padding', 2847)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 63 ' + region):
                    check_overlay(self.image, linked, 63)
                linked[start+offset] ^= 1

    def test_solution_editor_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(64, CODE)
        self.assertEqual(check_segment(self.image, linked, 64), (142, 0))
        self.assertEqual(check_overlay(self.image, linked, 64), (10536, 323, 130))
        stub = word(linked, 8) * 16 + 0x45700
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (56160, 10536, 646, 22))
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        names = self.map_entries(64)
        self.assertEqual([names[pos] for pos in entries], [
            'OVERRIDE_FRAME', 'FIND_GOAL_COLUMN', 'GOAL_FRAME', 'SETUP_GOAL_PREVIEW',
            'DRAW_GOAL_PREVIEW', 'PREVIEW_EVENT', 'UPDATE_GOAL_CONTROLS', 'SETUP_GOALS',
            'DRAW_GOAL_LABEL', 'SELECT_AREA', 'ADD_GOAL', 'CHANGE_GOAL', 'SOLVE_EVENT',
            'EDIT_GOALS', 'ADVANCED_GOALS', 'SET_ADVANCED_GOALS', 'REMAP_GOAL',
            'HAS_GOALS', 'REMOVE_GOAL', 'WRITE_GOALS', 'READ_GOALS', 'CLEAR_GOALS'])
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        fixups = unpack_from('<323H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[64].fixups)
        # Five callback pointers and 318 far calls. The event, label and
        # preview callbacks use resident entries even inside this overlay.
        self.assertEqual({p: unpack_from('<HBH', code, p) for p in fixups if code[p-3] != 0x9a},
                         {0xb1: (512, 0x68, 0x5c), 0x1881: (512, 0x68, 0x48),
                          0x1893: (512, 0x68, 0x48), 0x2496: (512, 0x68, 0x34),
                          0x249c: (512, 0x68, 0x39)})
        # The internal can_explode helper has no stub.
        prologues = {m.start() for m in re.finditer(b'\x55\x8b\xec', code)}
        self.assertEqual(prologues, set(entries) | {0x233b})
        for pos in (0x242b, 0x2568):
            self.assertEqual(code[pos-1:pos+1], b'\x0e\xe8')
            self.assertEqual(pos + 3 + unpack_from('<h', code, pos+1)[0], 0x233b)
        self.assertEqual(unpack_from('<6H', code, 0x194), (0x191, 0x188, 0x188, 0x191, 0x191, 0x191))
        events = unpack_from('<26H', code, 0x1a0)
        self.assertEqual([events[i] for i in (1, 5, 12, 25)], [0x153, 0x15d, 0x153, 0x16b])
        actions = unpack_from('<45H', code, 0x1191)
        for label, button, target in [(19002, 19013, 0xb4c), (19023, 19021, 0xcc8),
                                      (19024, 19022, 0xe44)]:
            self.assertEqual(actions[label-19002], target)
            self.assertEqual(actions[button-19002], target)

    def test_solution_editor_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        compare(self.image, linked, [('solution editor data', 0x4e9ba, 0x4ea46)])
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual([symbols[p] for p in range(0x386a, 0x3878, 2)],
                         ['DELAY_SET', 'GOAL_SLOT', 'SOLVE_TYPE', 'GOAL_COLUMN', 'ADVANCED',
                          'FAST_PREVIEW', 'ADVANCED_CHANGED'])
        self.assertEqual([symbols[p] for p in (0x7896, 0x7898, 0x7898+8*18, 0x792a)],
                         ['GOALS_ENABLED', 'GOALS', 'GOAL_DELAY', 'SOLVE_RESULT'])
        self.assertEqual(linked[ds+0x386a:ds+0x3878], bytes(14))
        self.assertEqual(unpack_from('<15H', linked, ds+0x3878),
                         (19028, 19029, 19012, 19013, 19021, 19022, 19040, 19044,
                          19038, 19045, 19039, 19030, 19005, 19025, 0))
        self.assertEqual(linked[ds+0x3896:ds+0x38f6],
                         b'SOLVE.ITF\0' + b'%d\0'*6 + b'%s\0' + b'%d\0'*7 +
                         b'solve.res\0' + b'%d\0'*8 + b'solve.res\0')

    def test_solution_editor_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 56160
        for region, offset in [('code', 0x194), ('code', 0x1191), ('code', 0x233b),
                               ('code', 10535), ('fixups', 10536), ('padding', 11311)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 64 ' + region):
                    check_overlay(self.image, linked, 64)
                linked[start+offset] ^= 1

    def test_hint_editor_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(65, CODE)
        self.assertEqual(check_segment(self.image, linked, 65), (117, 0))
        self.assertEqual(check_overlay(self.image, linked, 65), (5689, 209, 37))
        stub = word(linked, 8) * 16 + 0x45790
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (67472, 5689, 418, 17))
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        names = self.map_entries(65)
        self.assertEqual([names[pos] for pos in entries], [
            'HINT_HANDLE', 'CONFIRM_DELETE_HINT', 'HINT_VOICE_EVENT', 'MOVE_HINT',
            'SAVE_HINT', 'HINT_EVENT', 'HINT_INPUT', 'REGISTER_HINT', 'DRAW_HINT_HANDLES',
            'HINTS_VISIBLE', 'HIDE_HINTS', 'SHOW_HINTS', 'COUNT_HINTS', 'CLEAR_HINTS',
            'WRITE_HINTS', 'READ_HINTS', 'SHOW_HINT_BOX'])
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        fixups = unpack_from('<209H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[65].fixups)
        # 126 far calls, 79 references to the hint records and four callbacks.
        refs = [p for p in fixups if code[p-3] != 0x9a]
        self.assertEqual(len(refs), 83)
        self.assertEqual({p for p in refs if word(code, p) != 31*8},
                         {0x19f, 0x1b7, 0x7e9, 0x823})
        self.assertEqual(unpack_from('<H5xH', code, 0x19f), (9*8, 0x4c4f))
        self.assertEqual(unpack_from('<H5xH', code, 0x1b7), (65*8, 0x3e))
        self.assertEqual(unpack_from('<HBH', code, 0x7e9), (65*8, 0x68, 0x2a))
        self.assertEqual(unpack_from('<HBH', code, 0x823), (65*8, 0x68, 0x39))
        # add_hint and delete_hint are local to the overlay.
        prologues = {m.start() for m in re.finditer(b'\x55\x8b\xec', code)}
        self.assertEqual(prologues, set(entries) | {0x349, 0x3c3})
        self.assertEqual(unpack_from('<4H', code, 0xd48), (0xd20, 0x915, 0x92e, 0x9b1))
        self.assertEqual(unpack_from('<4H', code, 0x11ad), (0x1041, 0x1058, 0x106f, 0x1085))

    def test_hint_editor_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'hint editor data',
                                             0x4ea46, 0x4ea96), (80, 1))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual([symbols[p] for p in range(0x38f6, 0x3908, 2)],
                         ['HINT_RESULT', 'HINT_DISPLAY', 'HINT_X', 'HINT_Y', 'HINT_MOVED',
                          'HINT_NEW', 'HINT_VOICE', 'HINT_DRAGGING', 'TEMP_HINT'])
        self.assertEqual([symbols[p] for p in (0x7980, 0x7a7f)], ['HINT_TEXT', 'ACTIVE_HINT'])
        self.assertEqual(linked[ds+0x38f6:ds+0x3906], bytes(16))
        self.assertEqual(unpack_from('<20H', linked, ds+0x3906),
                         (0, 0, 0, 0, 0, 0, 21010, 0, 4000, 0, 0, 0, 44, 43,
                          0x4c4f, 0x1562, 0, 0, 8, 0))
        self.assertEqual(unpack_from('<7H', linked, ds+0x392e),
                         (21114, 21112, 21113, 21108, 21105, 21107, 0))
        self.assertEqual(linked[ds+0x393c:ds+0x3946], b'HINT.ITF\0\0')

    def test_hint_editor_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 67472
        for region, offset in [('code', 0x1b7), ('code', 0x3c3), ('code', 0x11ad),
                               ('code', 5688), ('fixups', 5689), ('padding', 6143)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 65 ' + region):
                    check_overlay(self.image, linked, 65)
                linked[start+offset] ^= 1

    def test_screen_capture_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(66, CODE)
        self.assertEqual(check_segment(self.image, linked, 66), (37, 0))
        self.assertEqual(check_overlay(self.image, linked, 66), (33, 3, 9))
        base = word(linked, 8) * 16
        stub = base + 0x45810
        self.assertEqual(unpack_from('<IHHH', linked, stub+4), (73616, 33, 6, 1))
        self.assertEqual(word(linked, stub+34), 0)
        self.assertEqual(self.map_entries(66), {0: 'CAPTURE_SCREEN'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + 73616
        self.assertEqual(unpack_from('<3H', linked, start+33), (0x1d, 0x15, 0x06))
        self.assertEqual([unpack_from('<BHH', linked, start+p) for p in (3, 18, 26)],
                         [(0x9a, 0x1233, 10*8), (0x9a, 0x2111, 18*8), (0x9a, 0x126f, 10*8)])
        # The resident frame handler calls the stub directly. Both tooltip
        # captures reference its FBOV row and pass separate DESCRIPT strings.
        self.assertEqual(unpack_from('<BHBHH', linked, base+0x15620+0x78a),
                         (0x68, 0x47c, 0x9a, 0x20, 0x4581))
        tooltip = payload + self.image.overlays[51].offset - self.image.fbov - 16
        self.assertEqual([unpack_from('<BHBHH', linked, tooltip+p) for p in (0x7f8, 0x852)],
                         [(0x68, 0x327b, 0x9a, 0x20, 66*8), (0x68, 0x3284, 0x9a, 0x20, 66*8)])

    def test_screen_capture_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 73616
        for region, offset in [('code', 14), ('code', 32), ('fixups', 33), ('padding', 47)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 66 ' + region):
                    check_overlay(self.image, linked, 66)
                linked[start+offset] ^= 1

    def test_progress_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(67, CODE)
        self.assertEqual(check_segment(self.image, linked, 67), (162, 0))
        self.assertEqual(check_overlay(self.image, linked, 67), (3743, 207, 19))
        stub = word(linked, 8) * 16 + 0x45840
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (73664, 3743, 414, 26))
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        names = self.map_entries(67)
        self.assertEqual([names[pos] for pos in entries], [
            'PROGRESS_DEFAULTS', 'VALID_PROGRESS', 'IS_GUEST', 'USE_GUEST', 'PUZZLE_SOLVED',
            'LAST_PLAYER', 'REMEMBER_PLAYER', 'PLAYER_NAME', 'UNUSED_SAVE_PATH',
            'READ_PLAYER_NAME', 'BIN_SIZE', 'BIN_SOLVED', 'PUZZLE_NAME', 'CHECK_SYSTEM_ID',
            'SYSTEM_ID', 'UNLOCK_PUZZLES', 'UNSOLVED_COUNT', 'PUZZLE_INDEX', 'CURRENT_BIN',
            'PUZZLE_NUMBER', 'PUZZLE_STATUS', 'RECORD_SOLUTION', 'NEXT_PUZZLE',
            'SAVE_PROGRESS', 'LOAD_PROGRESS', 'NEW_PROGRESS'])
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        self.assertEqual({m.start() for m in re.finditer(b'\x55\x8b\xec', code)}, set(entries))
        fixups = unpack_from('<207H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[67].fixups)
        # All data fixups address the packed progress record in 422B.
        data = [word(code, p) for p in fixups if code[p-3] != 0x9a]
        self.assertEqual(data, [31*8] * 106)
        self.assertEqual([word(code, p-2) for p in fixups if word(code, p) == 64*8],
                         [0x6b, 0x66])
        # Six built-in bins followed by the end index and the puzzle count.
        self.assertEqual([word(code, 0x4a+9*i) for i in range(8)],
                         [0, 40, 66, 96, 127, 156, 206, 206])
        # Local saves use relaxed far calls, including both solution paths.
        saves = [m.start() for m in re.finditer(b'\x0e\xe8', code)
                 if m.start()+4+unpack_from('<h', code, m.start()+2)[0] == 0x2fc]
        self.assertEqual(saves, [0xcb, 0x7b5, 0x7f0, 0x8ef, 0xa0e, 0xad2, 0xe79])

    def test_progress_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'progress data',
                                             0x4ea96, 0x4eb1e), (136, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        symbols = self.map_entries(83)
        self.assertEqual([symbols[p] for p in (0x3946, 0x3948, 0x7a84, 0x7a91, 0x7ae1,
                                               0x7b31, 0x7b45, 0x7cfc, 0x7cfe)],
                         ['PROGRESS_FILE', 'BIN_NAMES', 'PUZZLE_FILE', 'CANDIDATE_PATH',
                          'DEFAULT_SAVE', 'SAVED_NAME', 'PROGRESS_PATH', 'SAVE_HEADER', 'GUEST_NAME'])
        self.assertEqual(word(linked, ds+0x3946), 0x7ae1)
        prefixes = unpack_from('<7H', linked, ds+0x3948)
        self.assertEqual([linked[ds+p:linked.index(b'\0', ds+p)] for p in prefixes],
                         [b'TLEV', b'ELEV', b'MLEV', b'HLEV', b'RLEV', b'HH', b'*.TIM'])
        self.assertEqual(linked[ds+0x3956:ds+0x3989],
                         b'TIM.SAV\0rb\0wb+\0c:\\autoexec.bat\0rb\0c:\\config.sys\0rb\0')
        self.assertEqual(linked[ds+0x39ab:ds+0x39ce],
                         b'%s%d.LEV\0rb\0tim%02d.sav\0rb\0rb\0r+b\0\0')

    def test_progress_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 73664
        for region, offset in [('code', 0x4a), ('code', 0x7f0), ('code', 3742),
                               ('fixups', 3743), ('padding', 4175)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 67 ' + region):
                    check_overlay(self.image, linked, 67)
                linked[start+offset] ^= 1

    def test_part_loader_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(68, CODE)
        self.assertEqual(check_segment(self.image, linked, 68), (47, 0))
        self.assertEqual(check_overlay(self.image, linked, 68), (1433, 34, 19))
        base = word(linked, 8) * 16
        stub = base + 0x458f0
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (77840, 1433, 68, 3))
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        self.assertEqual(entries, [0x4f7, 0x464, 0])
        self.assertEqual(self.map_entries(68), {
            0: 'LOAD_PART_TYPE', 0x464: 'FREE_PART_TYPE', 0x4f7: 'MIRROR_VERTICES'})
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        fixups = unpack_from('<34H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[68].fixups)
        self.assertTrue(all(code[p-3] == 0x9a for p in fixups))
        calls = [(word(code, p), word(code, p-2)) for p in fixups]
        self.assertEqual(calls.count((19*8, 0x4d6)), 21)  # read_u16
        self.assertEqual([off for seg, off in calls if seg == 21*8], [0x3ec, 3, 0x178])
        # Local calls for horizontal, vertical and combined reflections.
        for pos in (0x380, 0x3d4, 0x42a):
            self.assertEqual(code[pos:pos+2], b'\x0e\xe8')
            self.assertEqual(pos+4+unpack_from('<h', code, pos+2)[0], entries[0])
        for site, slot in [(0x1a503, 0x2a), (0x1a52f, 0x25)]:
            self.assertEqual(unpack_from('<BHH', linked, base+site-self.image.header),
                             (0x9a, slot, 0x458f))

    def test_part_loader_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'part loader data',
                                             0x4eb1e, 0x4eb3e), (32, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x39ce:ds+0x39ee], b'PART%d.ANM\0PART%d.PAR\0PAR:\0PROP\0')
        # The property words enter the 72-byte descriptor in file order.
        start = fbov_directory(linked)[0] + 16 + 77840
        stores = re.findall(b'\x8b\x9f\xba\x04\x89\x47(.)', linked[start+0xcb:start+0x1bd])
        self.assertEqual(b''.join(stores), bytes.fromhex('36 38 3a 3c 40 32 34 2e 30 42 44'))

    def test_part_loader_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 77840
        for region, offset in [('code', 0xa9), ('code', 0x464), ('code', 0x4f7),
                               ('code', 1432), ('fixups', 1433), ('padding', 1519)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 68 ' + region):
                    check_overlay(self.image, linked, 68)
                linked[start+offset] ^= 1

    def test_level_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(69, CODE)
        self.assertEqual(check_segment(self.image, linked, 69), (77, 0))
        self.assertEqual(check_overlay(self.image, linked, 69), (5075, 163, 23))
        stub = word(linked, 8) * 16 + 0x45920
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (79360, 5075, 326, 9))
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        names = self.map_entries(69)
        self.assertEqual([names[pos] for pos in entries], [
            'READ_LEVEL_TEXT', 'SETUP_EDITOR', 'SETUP_PUZZLE', 'PART_NUMBER',
            'NUMBERED_PART', 'IS_LEVEL', 'SAVE_LEVEL', 'LOAD_LEVEL', 'ADVANCE_LEVEL'])
        start = fbov_directory(linked)[0] + 16 + offset
        code = linked[start:start+size]
        # Allocation and the seven record, list and file helpers are private.
        helpers = {0x91, 0xdd, 0x774, 0x7d0, 0x9bd, 0xcf2, 0xd31, 0xd6e}
        self.assertEqual({m.start() for m in re.finditer(b'\x55\x8b\xec', code)},
                         set(entries) | helpers)
        fixups = unpack_from('<163H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[69].fixups)
        # The only non-call fixup addresses the text of the first packed hint.
        self.assertEqual([(p, word(code, p)) for p in fixups if code[p-3] != 0x9a],
                         [(0x13b4, 31*8)])
        self.assertEqual(unpack_from('<HBH', code, 0x13ae), (261, 0x05, 0x678))

    def test_level_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'level data',
                                             0x4eb3e, 0x4eb56), (24, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x39ee:ds+0x3a06], b'rb\0wb\0rb\0LEVELS.INF\0rb\0\0')

    def test_level_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 79360
        for region, offset in [('code', 0xdd), ('code', 0x9bd), ('code', 0xfc7),
                               ('code', 5074), ('fixups', 5075), ('padding', 5423)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 69 ' + region):
                    check_overlay(self.image, linked, 69)
                linked[start+offset] ^= 1

    def test_tools_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(70, CODE)
        self.assertEqual(check_segment(self.image, linked, 70), (142, 0))
        self.assertEqual(check_overlay(self.image, linked, 70), (7981, 154, 63))
        base = word(linked, 8) * 16
        stub = base + 0x45970
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (84784, 7981, 308, 22))
        entries = [word(linked, stub+34+5*i) for i in range(count)]
        names = self.map_entries(70)
        self.assertEqual([names[pos] for pos in entries], [
            'PREVIEW_OUTSIDE', 'HANDLE_TOOLS', 'RESET_TOOLS', 'DUPLICATE_PART',
            'REMEMBER_TURN_EDIT', 'CAN_EDIT_PART', 'RESIZE_BOTTOM', 'RESIZE_TOP',
            'RESIZE_RIGHT', 'RESIZE_LEFT', 'RESIZE_SELECTION', 'ROTATE_PART',
            'FLIP_VERTICAL', 'FLIP_HORIZONTAL', 'START_DRAG', 'DRAG_KEYS',
            'DRAG_PART', 'DRAG_ROPE', 'DRAG_BELT', 'DRAG_SELECTION', 'FINISH_TURN_EDIT',
            'REMOVE_CURRENT_PART'])
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        code = linked[start:start+size]
        self.assertEqual({m.start() for m in re.finditer(b'\x55\x8b\xec', code)}, set(entries))
        fixups = unpack_from('<154H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[70].fixups)
        self.assertTrue(all(code[p-3] == 0x9a for p in fixups))
        # The main loop and the level loader use different resident slots.
        for site, slot in [(0x1a0fa, 0x2a), (0x1a1fe, 0x25), (0x1a21e, 0x25),
                           (0x1a26e, 0x20), (0x1a2d0, 0x84)]:
            self.assertEqual(unpack_from('<BHH', linked, base+site-self.image.header),
                             (0x9a, slot, 0x4597))
        for site in (0x1128, 0x122c):
            self.assertEqual(unpack_from('<BHH', linked, payload+79360+site-3),
                             (0x9a, 0x89, 70*8))

    def test_tools_dispatch(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        start = fbov_directory(linked)[0] + 16 + 84784
        code = linked[start:start+7981]
        self.assertEqual(unpack_from('<17H', code, 0x4ac), (
            0x222, 0x24a, 0x2e5, 0x2f3, 0x301, 0x30f, 0x1bb, 0x1ed, 0x19a,
            0x48e, 0x31d, 0x2b0, 0x397, 0x3de, 0x272, 0x412, 0x448))
        # Handles 16 and 17 detach separately and share the insert_part call.
        for site in (0x42a, 0x45d):
            self.assertEqual(unpack_from('<BHH', code, site), (0x9a, 0x2a22, 10*8))
        self.assertEqual(unpack_from('<BHH', code, 0x47d), (0x9a, 0x2a58, 10*8))
        for pos, target in zip(unpack_from('<4H', code, 0x1614),
                               (0x161c, 0x1793, 0x18d1, 0x1a6b)):
            self.assertEqual(code[pos:pos+3], b'\x90\x0e\xe8')
            self.assertEqual(pos+5+unpack_from('<h', code, pos+3)[0], target)

    def test_tools_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 84784
        for region, offset in [('code', 0x47d), ('code', 0x4ac), ('code', 0x1614),
                               ('code', 7980), ('fixups', 7981), ('padding', 8351)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 70 ' + region):
                    check_overlay(self.image, linked, 70)
                linked[start+offset] ^= 1

    def test_intro_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(71, CODE)
        self.assertEqual(check_segment(self.image, linked, 71), (42, 0))
        self.assertEqual(check_overlay(self.image, linked, 71), (1268, 71, 14))
        base = word(linked, 8) * 16
        stub = base + 0x45a00
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (93136, 1268, 142, 2))
        self.assertEqual([word(linked, stub+34+5*i) for i in range(count)], [0x249, 0])
        self.assertEqual(self.map_entries(71), {0: 'SIERRA_INTRO', 0x249: 'TITLE_INTRO'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        code = linked[start:start+size]
        fixups = unpack_from('<71H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[71].fixups)
        self.assertTrue(all(code[p-3] == 0x9a for p in fixups))
        # TITLE.ANM tags 1 and 3 select the same intermediate palette.
        self.assertEqual(unpack_from('<5H', code, 0x4ea),
                         (0x369, 0x35c, 0x369, 0x376, 0x383))
        # Resident calls carry the stub paragraph, menu calls the FBOV index.
        for site, slot in [(0x197e6, 0x25), (0x197ef, 0x20)]:
            self.assertEqual(unpack_from('<BHH', linked, base+site-self.image.header),
                             (0x9a, slot, 0x45a0))
        for site, slot in [(0x2b1, 0x25), (0x2ba, 0x20)]:
            self.assertEqual(unpack_from('<BHH', linked, payload+0x4f90+site),
                             (0x9a, slot, 71*8))

    def test_intro_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'intro data',
                                             0x4eb56, 0x4ebbc), (102, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x3a06:ds+0x3a6c],
                         b'SIERRA##.PAL\0SIERRA.SCR\0SIERRA.ANM\0TITLE.SCR\0TTLDARK.PAL\0'
                         b'TTLMED.PAL\0TTLLITE.PAL\0TITLE2.ANM\0TITLE.ANM\0\0')

    def test_intro_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 93136
        for region, offset in [('code', 0), ('code', 0x249), ('code', 0x4ea),
                               ('code', 1267), ('fixups', 1268), ('padding', 1423)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 71 ' + region):
                    check_overlay(self.image, linked, 71)
                linked[start+offset] ^= 1

    def test_backdrop_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(72, CODE)
        self.assertEqual(check_segment(self.image, linked, 72), (47, 0))
        self.assertEqual(check_overlay(self.image, linked, 72), (512, 6, 4))
        base = word(linked, 8) * 16
        stub = base + 0x45a30
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (94560, 512, 12, 3))
        self.assertEqual([word(linked, stub+34+5*i) for i in range(count)], [0x6c, 0x49, 0])
        self.assertEqual(self.map_entries(72), {
            0: 'OPEN_BACKDROP', 0x49: 'CLOSE_BACKDROP', 0x6c: 'DRAW_BACKDROP'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        fixups = unpack_from('<6H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[72].fixups)
        self.assertEqual([unpack_from('<BHH', linked, start+p-3) for p in fixups], [
            (0x9a, 0x154, 16*8), (0x9a, 0x154, 16*8), (0x9a, 0xac9, 16*8),
            (0x9a, 0x8e3, 16*8), (0x9a, 0xf43, 22*8), (0x9a, 0x82a, 16*8)])
        # The goal bar passes zero for the lower display, the dialog passes one.
        self.assertEqual(unpack_from('<BBBHH', linked, base+0x28369-self.image.header),
                         (0x6a, 0, 0x9a, 0x20, 0x45a3))
        self.assertEqual(unpack_from('<BBBHH', linked, payload+0x29d0+0xd18),
                         (0x6a, 1, 0x9a, 0x20, 72*8))
        for site, slot in [(0xaa, 0x2a), (0xf8, 0x25)]:
            self.assertEqual(unpack_from('<BHH', linked, payload+0x4f90+site),
                             (0x9a, slot, 72*8))

    def test_backdrop_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'backdrop data',
                                             0x4ebbc, 0x4ebc0), (4, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(unpack_from('<HH', linked, ds+0x3a6c), (0, 0))
        names = self.map_entries(83)
        self.assertEqual([names[p] for p in (0x4b8, 0x3a6c, 0x3a6e, 0x7c0c)],
                         ['BACKDROP_ACTIVE', 'BACKDROP_BITMAP', 'BACKDROP_FRAME', 'BACKDROP_WIDGET'])

    def test_backdrop_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 94560
        for region, offset in [('code', 0), ('code', 0x49), ('code', 0x6c),
                               ('code', 511), ('fixups', 512), ('padding', 527)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 72 ' + region):
                    check_overlay(self.image, linked, 72)
                linked[start+offset] ^= 1

    def test_signin_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(73, CODE)
        self.assertEqual(check_segment(self.image, linked, 73), (62, 0))
        self.assertEqual(check_overlay(self.image, linked, 73), (2505, 110, 11))
        base = word(linked, 8) * 16
        stub = base + 0x45a60
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (95088, 2505, 220, 6))
        self.assertEqual([word(linked, stub+34+5*i) for i in range(count)],
                         [0, 0x6cb, 0x82d, 0x304, 0x1c7, 0x7ab])
        self.assertEqual(self.map_entries(73), {
            0: 'OPEN_SIGNIN', 0x1c7: 'LIST_PLAYERS', 0x304: 'SIGNIN_EVENT',
            0x6cb: 'PLAYER_INPUT', 0x7ab: 'SIGN_IN', 0x82d: 'DRAW_PLAYERS'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        fixups = unpack_from('<110H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[73].fixups)
        # List draw/input and dialog events take far pointers to the resident stubs.
        callbacks = [p for p in fixups if word(linked, start+p) == 73*8]
        self.assertEqual([unpack_from('<BHBH', linked, start+p-1) for p in sorted(callbacks)],
                         [(0x68, 73*8, 0x68, slot) for slot in (0x2a, 0x25, 0x2f)])
        self.assertEqual(sum(linked[start+p-3] == 0x9a for p in fixups), 107)
        self.assertEqual(unpack_from('<BHH', linked, base+0x1a10b-self.image.header),
                         (0x9a, 0x39, 0x45a6))
        for site in (0x5278, 0x5433):
            self.assertEqual(unpack_from('<BHH', linked, payload+site), (0x9a, 0x39, 73*8))

    def test_signin_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'sign-in data',
                                             0x4ebc0, 0x4ec04), (68, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x3a70:ds+0x3a7b], b'SIGNIN.RES\0')
        self.assertEqual(unpack_from('<7H', linked, ds+0x3a7b),
                         (25010, 25007, 25006, 25005, 25003, 25002, 0))
        self.assertEqual(linked[ds+0x3a89:ds+0x3ab4],
                         b'wb\0TIM*.SAV\0SIGNIN.ITF\0sign_in.bmp\0wt\0\n\0 \0\0')

    def test_signin_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 95088
        for region, offset in [('code', 0), ('code', 0x304), ('code', 2504),
                               ('fixups', 2505), ('padding', 2735)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 73 ' + region):
                    check_overlay(self.image, linked, 73)
                linked[start+offset] ^= 1

    def test_loadsave_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(74, CODE)
        self.assertEqual(check_segment(self.image, linked, 74), (42, 0))
        self.assertEqual(check_overlay(self.image, linked, 74), (208, 8, 0))
        stub = word(linked, 8) * 16 + 0x45aa0
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (97824, 208, 16, 2))
        self.assertEqual([word(linked, stub+34+5*i) for i in range(count)], [0xa2, 0])
        self.assertEqual(self.map_entries(74), {0: 'CHOOSE_LOAD_SAVE', 0xa2: 'LOADSAVE_EVENT'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        fixups = unpack_from('<8H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[74].fixups)
        # The panel calls the chooser, which passes the other stub to run_dialog.
        self.assertEqual(unpack_from('<BHH', linked, payload+0x6ad0+0x360), (0x9a, 0x25, 74*8))
        self.assertEqual(unpack_from('<BHBH', linked, start+0x5d), (0x68, 74*8, 0x68, 0x20))
        self.assertEqual([unpack_from('<BHH', linked, start+p-3) for p in fixups if p != 0x5e], [
            (0x9a, 0x3c5, 23*8), (0x9a, 0x75, 50*8), (0x9a, 0x3e, 50*8),
            (0x9a, 0x503, 9*8), (0x9a, 0x15ec, 22*8), (0x9a, 0xa, 23*8), (0x9a, 0x1233, 10*8)])

    def test_loadsave_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'load/save data',
                                             0x4ec04, 0x4ec1a), (22, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(unpack_from('<4H', linked, ds+0x3ab4), (14008, 14007, 14005, 0))
        self.assertEqual(linked[ds+0x3abc:ds+0x3aca], b'LOADSAVE.ITF\0\0')
        self.assertEqual(self.map_entries(83)[0x7ca2], 'LOADSAVE_RESULT')

    def test_loadsave_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 97824
        for region, offset in [('code', 0), ('code', 0xa2), ('code', 207),
                               ('fixups', 208), ('fixups', 223)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 74 ' + region):
                    check_overlay(self.image, linked, 74)
                linked[start+offset] ^= 1

    def test_tour_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(75, CODE)
        self.assertEqual(check_segment(self.image, linked, 75), (52, 0))
        self.assertEqual(check_overlay(self.image, linked, 75), (692, 36, 4))
        stub = word(linked, 8) * 16 + 0x45ad0
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (98048, 692, 72, 4))
        self.assertEqual([word(linked, stub+34+5*i) for i in range(count)],
                         [0x289, 0x2af, 0x231, 0])
        self.assertEqual(self.map_entries(75), {
            0: 'SHOW_TOUR', 0x231: 'TOUR_EVENT', 0x289: 'TOUR_INPUT', 0x2af: 'DRAW_TOUR'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        fixups = unpack_from('<36H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[75].fixups)
        # The menu and the replay widget's notification both enter show_tour.
        for site in (0x29d0+0xf3, 0x4f90+0x496):
            self.assertEqual(unpack_from('<BHH', linked, payload+site), (0x9a, 0x2f, 75*8))
        self.assertEqual({p: word(linked, start+p)//8 for p in fixups if linked[start+p-3] != 0x9a},
                         {0x13b: 75, 0x1b3: 31, 0x1c5: 75, 0x1d5: 75, 0x1f3: 31, 0x201: 31})
        self.assertEqual([word(linked, start+p) for p in (0x13e, 0x1cc, 0x1dc)],
                         [0x2a, 0x25, 0x20])
        self.assertEqual(unpack_from('<8H', linked, start+0x279), (0x24a, 0x267) + (0x26d,)*6)

    def test_tour_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'tour data',
                                             0x4ec1a, 0x4ec54), (58, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(unpack_from('<9H', linked, ds+0x3aca),
                         (28005, 28006, 28007, 28008, 28009, 28010, 28004, 28003, 0))
        self.assertEqual(linked[ds+0x3adc:ds+0x3b04],
                         b'TOUR.ITF\0sign_in.bmp\0TIM.SAV\0TOUR%d.REC\0')
        names = self.map_entries(83)
        self.assertEqual((names[0x7ca4], names[0x7ca6]), ('TOUR_RESULT', 'TOUR_PATH'))

    def test_tour_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 98048
        for region, offset in [('code', 0), ('code', 0x279), ('code', 691),
                               ('fixups', 692), ('padding', 767)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 75 ' + region):
                    check_overlay(self.image, linked, 75)
                linked[start+offset] ^= 1

    def test_preferences_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(76, CODE)
        self.assertEqual(check_segment(self.image, linked, 76), (47, 0))
        self.assertEqual(check_overlay(self.image, linked, 76), (876, 42, 16))
        stub = word(linked, 8) * 16 + 0x45b10
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (98816, 876, 84, 3))
        self.assertEqual([word(linked, stub+34+5*i) for i in range(count)], [0x240, 0xaf, 0])
        self.assertEqual(self.map_entries(76), {
            0: 'SHOW_PREFERENCES', 0xaf: 'OPEN_PREFERENCES', 0x240: 'PREFERENCE_EVENT'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        fixups = unpack_from('<42H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[76].fixups)
        self.assertEqual(unpack_from('<BHH', linked, payload+0x4f90+0x329), (0x9a, 0x2a, 76*8))
        self.assertEqual(unpack_from('<BHBH', linked, start+0x3a), (0x68, 76*8, 0x68, 0x20))
        self.assertEqual(sum(linked[start+p-3] == 0x9a for p in fixups), 41)
        # Calls into list_languages and change_language in resident segment 0A1F.
        self.assertEqual([word(linked, start+p-2) for p in fixups if word(linked, start+p) == 8],
                         [0x49d, 0x36b])
        table = unpack_from('<20H', linked, start+0x344)
        self.assertEqual({29002+i: dest for i, dest in enumerate(table) if dest != 0x341}, {
            29002: 0x2c7, 29003: 0x263, 29004: 0x287, 29006: 0x2c0, 29014: 0x25b,
            29015: 0x2cf, 29017: 0x28f, 29020: 0x2ea, 29021: 0x300})

    def test_preferences_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'preferences data',
                                             0x4ec54, 0x4ecbc), (104, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x3b04:ds+0x3b32], b'\0\0None' + bytes(40))
        self.assertEqual(unpack_from('<10H', linked, ds+0x3b32),
                         (29014, 29003, 29004, 29006, 29017, 29020, 29021, 29015, 29002, 0))
        self.assertEqual(linked[ds+0x3b46:ds+0x3b6c],
                         b'USERPREF.ITF\0sign_in.bmp\0LANGUAGE.RES\0')
        names = self.map_entries(83)
        self.assertEqual((names[0x7cf6], names[0x7cf8]), ('ORIGINAL_LANGUAGE', 'CURRENT_LANGUAGE'))

    def test_preferences_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 98816
        for region, offset in [('code', 0), ('code', 0xaf), ('code', 0x240), ('code', 875),
                               ('fixups', 876), ('padding', 975)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 76 ' + region):
                    check_overlay(self.image, linked, 76)
                linked[start+offset] ^= 1

    def test_system_strings_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_segment(self.image, linked, 77), (37, 0))
        self.assertEqual(check_overlay(self.image, linked, 77), (397, 15, 5))
        stub = word(linked, 8) * 16 + 0x45b40
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (99792, 397, 30, 1))
        self.assertEqual(word(linked, stub+34), 0)
        self.assertEqual(self.map_entries(77), {0: 'LOAD_SYSTEM_STRINGS'})
        start = fbov_directory(linked)[0] + 16 + offset
        fixups = unpack_from('<15H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[77].fixups)
        self.assertEqual([unpack_from('<BHH', linked, start+p-3) for p in fixups], [
            (0x9a, 0x3d77, 0), (0x9a, 0x4306, 0), (0x9a, 0x12bf, 0),
            (0x9a, 0x485, 8*8), (0x9a, 0x4d37, 0), (0x9a, 0x4306, 0),
            (0x9a, 0x43c4, 0), (0x9a, 0x3d77, 0), (0x9a, 0x4820, 0),
            (0x9a, 0x418e, 0), (0x9a, 0x43c4, 0), (0x9a, 0x4431, 0),
            (0x9a, 0x43c4, 0), (0x9a, 0x418e, 0), (0x9a, 0x130c, 0)])
        code = word(linked, 8) * 16 + self.image.segments[1].base
        for site, path in [(0x1e4, 0xa2), (0x482, 0x61e2)]:
            self.assertEqual(unpack_from('<BHBHH', linked, code+site-3),
                             (0x68, path, 0x9a, 0x20, 0x45b4))

    def test_system_strings_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'system strings data',
                                             0x4ecbc, 0x4ecf2), (54, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        slots = unpack_from('<11H', linked, ds+0x3b6c)
        self.assertEqual(slots, tuple(range(0x7cf8, 0x7d0e, 2)))
        names = self.map_entries(83)
        self.assertEqual([names[p] for p in slots], [
            'CURRENT_LANGUAGE', 'NO_GOAL_TEXT', 'SAVE_HEADER', 'GUEST_NAME', 'EXIT_TEXT',
            'MEMORY_ERROR', 'MEMORY_AVAILABLE', 'MEMORY_REQUIRED', 'EASY_START_DISK',
            'EASY_START_SETUP', 'QUIT_PROMPT'])
        self.assertEqual(names[0x7d0e], 'SYSTEM_BUFFER')
        self.assertEqual(linked[ds+0x3b82:ds+0x3ba2], b'SYSTEM.RES\0rb\0rb\0SYSERR: 82594\n\0')

    def test_system_strings_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 99792
        for region, offset in [('code', 0), ('code', 396), ('fixups', 397), ('padding', 431)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 77 ' + region):
                    check_overlay(self.image, linked, 77)
                linked[start+offset] ^= 1

    def test_credits_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(78, CODE)
        self.assertEqual(check_segment(self.image, linked, 78), (57, 0))
        self.assertEqual(check_overlay(self.image, linked, 78), (1089, 38, 3))
        base = word(linked, 8) * 16
        stub = base + 0x45b70
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (100224, 1089, 76, 5))
        self.assertEqual([word(linked, stub+34+5*i) for i in range(count)],
                         [0x408, 0x1ee, 0x1b1, 0x19f, 0])
        self.assertEqual(self.map_entries(78), {
            0: 'CREDITS', 0x19f: 'CREDITS_EVENT', 0x1b1: 'SCROLL_CREDITS',
            0x1ee: 'DRAW_CREDITS', 0x408: 'ANIMATE_HANDS'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        fixups = unpack_from('<38H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[78].fixups)
        callbacks = [p for p in fixups if word(linked, start+p) == 78*8]
        self.assertEqual([unpack_from('<BHBH', linked, start+p-1) for p in sorted(callbacks)],
                         [(0x68, 78*8, 0x68, slot) for slot in (0x25, 0x2a, 0x20, 0x2f)])
        self.assertEqual(sum(linked[start+p-3] == 0x9a for p in fixups), 34)
        # Startup calls the resident stub directly. The menu uses an overlay fixup.
        self.assertEqual(unpack_from('<BHH', linked, base+0x197f8-self.image.header),
                         (0x9a, 0x34, 0x45b7))
        self.assertEqual(unpack_from('<BHH', linked, payload+0x4f90+0x2c3), (0x9a, 0x34, 78*8))

    def test_credits_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'credits data',
                                             0x4ecf2, 0x4ed22), (48, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(unpack_from('<12B', linked, ds+0x3ba2),
                         (14, 10, 2, 9, 11, 3, 3, 9, 15, 11, 3, 9))
        self.assertEqual(linked[ds+0x3bae:ds+0x3bd2],
                         b'CREDITS.ITF\0CREDITS.RES\0CREDITS.BMP\0')
        names = self.map_entries(83)
        self.assertEqual([names[p] for p in (0x67eb, 0x7d10, 0x7d12)],
                         ['CREDITS_TICKS', 'CREDITS_DONE', 'CREDITS_SCROLL'])

    def test_credits_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 100224
        for region, offset in [('code', 0), ('code', 0x1ee), ('code', 1088),
                               ('fixups', 1089), ('padding', 1167)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 78 ' + region):
                    check_overlay(self.image, linked, 78)
                linked[start+offset] ^= 1

    def test_bin_completion_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(79, CODE)
        self.assertEqual(check_segment(self.image, linked, 79), (42, 0))
        self.assertEqual(check_overlay(self.image, linked, 79), (282, 19, 0))
        stub = word(linked, 8) * 16 + 0x45bb0
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (101392, 282, 38, 2))
        self.assertEqual([word(linked, stub+34+5*i) for i in range(count)], [0x107, 0])
        self.assertEqual(self.map_entries(79), {0: 'SHOW_BIN_SOLVED', 0x107: 'BIN_SOLVED_EVENT'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        fixups = unpack_from('<19H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[79].fixups)
        # The puzzle completion dialog passes record_solution's result in SI.
        self.assertEqual(unpack_from('<BBHH', linked, payload+0x9f80+0x7f),
                         (0x56, 0x9a, 0x25, 79*8))
        self.assertEqual(unpack_from('<BHBH', linked, start+0xcd), (0x68, 79*8, 0x68, 0x20))
        self.assertEqual(sum(linked[start+p-3] == 0x9a for p in fixups), 18)
        # The two string groups differ in the original executable.
        self.assertEqual(unpack_from('<BHBHH', linked, start+0x4b),
                         (0x68, 14000, 0x9a, 0x133, 20*8))
        self.assertEqual(unpack_from('<BHBHH', linked, start+0xdb),
                         (0x68, 6000, 0x9a, 0x4bb, 20*8))

    def test_bin_completion_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'bin completion data',
                                             0x4ed22, 0x4ed3c), (26, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x3bd2:ds+0x3bec], b'BINSOLVE.ITF\0binsolve.res\0')
        names = self.map_entries(83)
        self.assertEqual((names[0x7d14], names[0x7e12]), ('BIN_MESSAGE', 'BIN_SOLVED_DONE'))

    def test_bin_completion_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 101392
        for region, offset in [('code', 0), ('code', 0x107), ('code', 281),
                               ('fixups', 282), ('fixups', 319)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 79 ' + region):
                    check_overlay(self.image, linked, 79)
                linked[start+offset] ^= 1

    def test_puzzle_title_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(80, CODE)
        self.assertEqual(check_segment(self.image, linked, 80), (47, 0))
        self.assertEqual(check_overlay(self.image, linked, 80), (593, 30, 3))
        stub = word(linked, 8) * 16 + 0x45be0
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (101712, 593, 60, 3))
        self.assertEqual([word(linked, stub+34+5*i) for i in range(count)], [0x13d, 0x155, 0])
        self.assertEqual(self.map_entries(80), {
            0: 'SHOW_PUZZLE_TITLE', 0x13d: 'PUZZLE_TITLE_EVENT', 0x155: 'DRAW_PUZZLE_TITLE'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        fixups = unpack_from('<30H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[80].fixups)
        # The number and title share a painter. The dialog has a separate event callback.
        callbacks = [p for p in fixups if word(linked, start+p) == 80*8]
        self.assertEqual([unpack_from('<BHBH', linked, start+p-1) for p in sorted(callbacks)],
                         [(0x68, 80*8, 0x68, slot) for slot in (0x25, 0x25, 0x20)])
        self.assertEqual(sum(linked[start+p-3] == 0x9a for p in fixups), 27)
        for site in (0x4f90+0x383, 0x4f90+0x468, 0x5720+0x5c5, 0x5720+0x7c1, 0x6ad0+0x3f2):
            self.assertEqual(unpack_from('<BHH', linked, payload+site), (0x9a, 0x2a, 80*8))

    def test_puzzle_title_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'puzzle title data',
                                             0x4ed3c, 0x4ed50), (20, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(linked[ds+0x3bec:ds+0x3c00], b'PUZZDISP.ITF\0%Fs %d\0')
        names = self.map_entries(83)
        self.assertEqual([names[p] for p in (0x7e14, 0x7e2c, 0x7e40)],
                         ['PUZZLE_BOX', 'PUZZLE_LABEL', 'PUZZLE_TITLE_DONE'])

    def test_puzzle_title_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 101712
        for region, offset in [('code', 0), ('code', 0x13d), ('code', 0x155),
                               ('code', 592), ('fixups', 593), ('padding', 655)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 80 ' + region):
                    check_overlay(self.image, linked, 80)
                linked[start+offset] ^= 1

    def test_split_screen_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(81, CODE)
        self.assertEqual(check_segment(self.image, linked, 81), (37, 0))
        self.assertEqual(check_overlay(self.image, linked, 81), (114, 6, 2))
        base = word(linked, 8) * 16
        stub = base + 0x45c10
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (102368, 114, 12, 1))
        self.assertEqual(word(linked, stub+34), 0)
        self.assertEqual(self.map_entries(81), {0: 'ENSURE_SPLIT_SCREEN'})
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        fixups = unpack_from('<6H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[81].fixups)
        # Palette, cursor, screen split, clipping and two rectangle fills.
        self.assertEqual([unpack_from('<BHH', linked, start+p-3) for p in sorted(fixups)], [
            (0x9a, 0x233c, 4*8), (0x9a, 0x53a, 18*8), (0x9a, 0x1e72, 18*8),
            (0x9a, 0x2fa, 9*8), (0x9a, 0x384e, 4*8), (0x9a, 0x384e, 4*8)])
        # The resident loop and the menu, intro and credits overlays share the stub.
        self.assertEqual(unpack_from('<BHH', linked, base+0x1a00f-self.image.header),
                         (0x9a, 0x20, 0x45c1))
        for site in (0x4f90+0x2c8, 0x16bd0+0x256, 0x18780+0x7d):
            self.assertEqual(unpack_from('<BHH', linked, payload+site), (0x9a, 0x20, 81*8))

    def test_split_screen_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 102368
        for region, offset in [('code', 0), ('code', 113), ('fixups', 114),
                               ('fixups', 125), ('padding', 126), ('padding', 127)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 81 ' + region):
                    check_overlay(self.image, linked, 81)
                linked[start+offset] ^= 1

    def test_device_overlay(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertNotIn(82, CODE)
        self.assertEqual(check_segment(self.image, linked, 82), (262, 0))
        self.assertEqual(check_overlay(self.image, linked, 82), (9842, 65, 44))
        base = word(linked, 8) * 16
        stub = base + 0x45c40
        offset, size, fixbytes, count = unpack_from('<IHHH', linked, stub+4)
        self.assertEqual((offset, size, fixbytes, count), (102496, 9842, 130, 46))
        entries = tuple(word(linked, stub+34+5*i) for i in range(count))
        self.assertEqual(entries, self.image.overlays[82].entries)
        names = self.map_entries(82)
        self.assertEqual(set(names), set(entries))
        slots = {0x20+5*i: names[addr] for i, addr in enumerate(entries)}
        self.assertEqual([slots[i] for i in (0x20, 0x48, 0x75, 0xb6, 0xca, 0xcf, 0x101)],
                         ['ROLLING_FRAMES', 'INIT_MATERIAL', 'CHECK_LASER', 'ACTIVATE_NEARBY',
                          'PIPE_DIRECTION', 'ENTER_PIPE', 'RECTANGLE_VERTICES'])
        payload = fbov_directory(linked)[0] + 16
        start = payload + offset
        # Four private gear impulse helpers have no stub slots.
        functions = {m.start() for m in re.finditer(b'\x55\x8b\xec', linked[start:start+size])}
        self.assertEqual(functions, set(entries) | {0x1085, 0x10a0, 0x10bf, 0x10da})
        fixups = unpack_from('<65H', linked, start+size)
        self.assertEqual(fixups, self.image.overlays[82].fixups)
        self.assertTrue(all(linked[start+p-3] == 0x9a for p in fixups))
        # Check both MZ paragraph references and overlay directory references.
        for site, slot in [(0x2b143, 0xb6), (0x2e13c, 0x101), (0x320cc, 0xca), (0x320e4, 0xcf)]:
            self.assertEqual(unpack_from('<BHH', linked, base+site-self.image.header),
                             (0x9a, slot, 0x45c4))
        for site, slot in [(0x201a, 0x75), (0x2142, 0x20), (0x247a, 0x20),
                           (0x13be9, 0x48), (0x14754, 0x48)]:
            self.assertEqual(unpack_from('<BHH', linked, payload+site), (0x9a, slot, 82*8))

    def test_device_data(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'device data',
                                             0x4ed50, 0x4edc2), (114, 0))
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        self.assertEqual(word(linked, ds+0x3c00), 120)
        self.assertEqual(unpack_from('<8h', linked, ds+0x3c62), (592, 0, 0, 592, -592, 0, 0, -592))
        names = self.map_entries(83)
        self.assertEqual([names[p] for p in (0x7e42, 0x7e44, 0x7e4e, 0x7e8e)],
                         ['DRAWING_LASER', 'LASER_FRAMES', 'MIXER_FRAMES', 'MIXER_END'])

    def test_device_overlay_corruption(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        start = fbov_directory(linked)[0] + 16 + 102496
        for region, offset in [('code', 0), ('code', 0x1085), ('code', 9841),
                               ('fixups', 9842), ('fixups', 9971), ('padding', 9972),
                               ('padding', 10015)]:
            with self.subTest(offset=offset):
                linked[start+offset] ^= 1
                with self.assertRaisesRegex(ValueError, 'Overlay 82 ' + region):
                    check_overlay(self.image, linked, 82)
                linked[start+offset] ^= 1

    def test_dgroup(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        seg = self.image.segments[83]
        self.assertEqual((seg.paragraph, seg.start, seg.end, seg.flags), (0x45d5, 0, 0x906c, 0))
        self.assertEqual(check_segment(self.image, linked, 83), (36972, 1147))
        ds = word(linked, 8) * 16 + seg.base
        self.assertIn(b'Copyright 1993 Borland Intl.', linked[ds:ds+0xa2])
        self.assertEqual(unpack_from('<4H', linked, ds+0x619e), (0x92b3, 0x92b8, 0x92b8, 0x92b8))
        # Only far startup and shutdown entries have a relocated segment word.
        callbacks = range(0x61a6, 0x61e2, 6)
        records = {off for off, para in relocation_records(linked) if para == seg.paragraph}
        self.assertEqual([p for p in callbacks if p+4 in records], [0x61a6, 0x61ac, 0x61be, 0x61d6, 0x61dc])
        self.assertEqual(linked[ds+0x61e2:ds+seg.end], bytes(11914))
        names = self.map_entries(83)
        for offset, name in [(0x214, 'FRAME_SCRATCH'), (0x4a2, '_STKLEN'),
                             (0x4ba, 'PART_TYPES'), (0x6ec, 'DESCRIPTORS'),
                             (0x30d4, 'LEVEL_NUMBER'), (0x502e, 'SOLID_SPAN'),
                             (0x5ba4, '_NFILE'), (0x5bd2, '_HEAPLEN'),
                             (0x612a, '_ARGV'), (0x8d54, '_ATEXITTBL')]:
            self.assertEqual(names[offset], name)

    def test_conversion_vector(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        member = self.image.segments[84]
        self.assertEqual(member, (0x4bee, 0x000d, 4, 0x000e))
        self.assertEqual(check_segment(self.image, linked, 84), (2, 0))
        symbols = (ROOT / 'build' / 'PARTIAL.MAP').read_text(encoding='cp437')
        self.assertRegex(symbols, r'4BEEEH\s+4BEEFH\s+00002H\s+_CVTSEG\s+DATA')
        ds = base + self.image.segments[83].base
        vector = base + member.base + member.start
        self.assertEqual(vector - ds, 0x619e)
        self.assertEqual(self.map_entries(83)[vector-ds], '_REALCVTVECTOR')
        target = word(linked, vector)
        self.assertEqual(target, 0x92b3)
        # CVTFAK writes the print prefix, then the common diagnostic
        # shared with scanf, and jumps to _abort.
        first = self.image.header + target
        self.assertEqual(check_ordered_range(self.image, linked, 'CVTFAK', first, first+31), (31, 0))
        code = linked[base+target:base+target+31]
        prefix, message = word(code, 1), word(code, 22)
        diagnostic = (linked[ds+prefix:ds+prefix+word(code, 9)] +
                      linked[ds+message:ds+message+word(code, 19)])
        self.assertEqual(diagnostic, b'printf : floating point formats not linked\r\n')
        self.assertEqual((target + len(code) + word(code, 29)) & 0xffff, 0x143a)
        self.assertEqual(self.map_entries(0)[0x143a], 'ABORT')

    def test_conversion_vector_extent(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        base = word(linked, 8) * 16
        for offset in (0x4beed, 0x4bef0):
            linked[base+offset] ^= 1
            self.assertEqual(check_segment(self.image, linked, 84), (2, 0))
            linked[base+offset] ^= 1
        _, table, _ = fbov_directory(linked)
        linked[table+8*84] ^= 1
        with self.assertRaisesRegex(ValueError, '4BEE FBOV row'):
            check_segment(self.image, linked, 84)

    def test_dgroup_members(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        _, table, _ = fbov_directory(linked)
        symbols = (ROOT / 'build' / 'PARTIAL.MAP').read_text(encoding='cp437')
        # TLINK gives zero-length markers the same start as the next
        # member. Only their own FBOV row and its relocation belong to them.
        for index, (name, size) in DGROUP_PARTS.items():
            with self.subTest(member=name):
                seg = self.image.segments[index]
                start = seg.base + seg.start
                self.assertEqual(seg.end, (seg.start - 1) & 0xffff)
                self.assertRegex(symbols, rf'{start:05X}H\s+\w+H\s+{size:05X}H\s+{name}\s')
                self.assertEqual(check_segment(self.image, linked, index),
                                 (size, {87: 3, 89: 2}.get(index, 0)))
                if not size:
                    pos = word(linked, 8) * 16 + start
                    linked[pos] ^= 1
                    self.assertEqual(check_segment(self.image, linked, index), (0, 0))
                    linked[pos] ^= 1
                linked[table+8*index] ^= 1
                with self.assertRaisesRegex(ValueError, 'FBOV row'):
                    check_segment(self.image, linked, index)
                linked[table+8*index] ^= 1

    def test_scan_vectors(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        ds = base + self.image.segments[83].base
        self.assertEqual(self.map_entries(83)[0x61a0], '_SCANTODVECTOR')
        target = word(linked, ds+0x619e) + 5
        self.assertEqual(unpack_from('<3H', linked, ds+0x61a0), (target,)*3)
        prefix = ds + word(linked, base+target+1)
        self.assertEqual(linked[prefix:prefix+5], b' scan')

    def test_initial_stack(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        self.assertEqual(self.image.segments[93], (0x4edc, 0x80, 0, 0))
        self.assertEqual(unpack_from('<HH', linked, 14), (0x4edc, 0x80))
        self.assertEqual(check_segment(self.image, linked, 93), (128, 0))
        end = fbov_directory(linked)[0]
        self.assertEqual(linked[end-132:end], bytes(132))
        for pos in (14, 16):
            linked[pos] ^= 1
            with self.assertRaisesRegex(ValueError, 'SS:SP'):
                check_segment(self.image, linked, 93)
            linked[pos] ^= 1

    def test_part_descriptors(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        ds = word(linked, 8) * 16 + self.image.segments[83].base
        for i, pointer in enumerate(unpack_from('<281H', linked, ds+0x4ba)):
            if i in (203, 205, 271, 280):
                index = 121
            elif 111 <= i <= 115 or 128 <= i <= 135 or 140 <= i <= 147 or i >= 149:
                index = 110
            else:
                index = i
            self.assertEqual(pointer, 0x6ec + 72*index, i)
        # Each populated callback slot needs one far pointer relocation.
        sites = set()
        for row in range(0x6ec, 0x30d4, 72):
            for p in range(row, row+32, 4):
                offset, para = unpack_from('<HH', linked, ds+p)
                if offset or para:
                    sites.add(p+2)
                    self.assertIn(para, (0x1562, 0x1a31, 0x2354, 0x45c4))
                    if para == 0x45c4:
                        self.image.destination(para, offset)
            self.assertEqual(linked[ds+row+46:ds+row+72], bytes(26))
        self.assertEqual(len(sites), 1062)
        self.assertEqual(sites, {off for off, para in relocation_records(linked)
                                 if para == 0x45d5 and 0x6ec <= off < 0x30d4})

    def test_complete_overlay_set(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        end, table, count = fbov_directory(linked)
        self.assertEqual(list(OVERLAYS), list(self.image.overlays))
        self.assertEqual(linked[table:table+8*count],
                         self.image.data[self.image.table:self.image.table+8*count])
        # Include the paragraph padding between all 34 resident stubs.
        base = word(linked, 8) * 16
        self.assertEqual(linked[base+0x45210:base+0x45d50], self.image.data[0x4a610:0x4b150])
        self.assertEqual(len(linked)-end-16, 112512)
        self.assertEqual(linked[end+16:], self.image.data[self.image.fbov+16:])

    def test_overlay_payload_extent(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        end = fbov_directory(linked)[0]
        # A self-consistent FBOV length must still match TIM2's last overlay.
        linked.extend(bytes(16))
        pack_into('<I', linked, end+4, len(linked)-end-16)
        with self.assertRaisesRegex(ValueError, 'FBOV payload length differs'):
            check_overlay(self.image, linked, 82)

    def test_medium_model_runtime(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_ordered_range(self.image, linked, 'CM.LIB', 0x67f1, 0xf5f6),
                         (36357, 109))
        # CM.LIB repeats THEADR names for near and far string operations.
        # Both sets of public symbols must come from the linker.
        symbols = self.map_entries(0)
        for offset, name in [(0x13f1, '_ABORT'), (0x3bfb, 'ATOL'), (0x3c6b, 'ATOI'),
                             (0x49eb, 'MEMCPY'), (0x4a32, 'MEMSET'),
                             (0xa132, '_FMEMCMP'), (0xa15a, '_FMEMCPY'),
                             (0xa17e, '_FSETMEM'), (0xa1a4, '_FMEMSET'), (0xa1c6, '_FSTRCMP')]:
            self.assertEqual(symbols[offset], name)
        calls = [off for _, para, off in self.image.calls()
                 if para == 0 and 0x3bfb <= off < 0x3c7c]
        self.assertEqual(calls, [0x3bfb] * 6)

    def test_cpp_string_runtime(self):
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        base = word(linked, 8) * 16
        seg = self.image.segments[30]
        code = linked[base+seg.base:base+seg.base+seg.end]
        entries = [m.start() for m in re.finditer(b'\x55\x8b\xec', code)]
        self.assertEqual(entries, [
            0x005, 0x0d3, 0x2c2, 0x32c, 0x3ce, 0x470, 0x510, 0x5c5, 0x612,
            0x671, 0x6ca, 0x718, 0x755, 0x8a7, 0x8c4, 0x8e1, 0x8fe, 0x91b, 0x945,
        ])
        symbols = (ROOT / 'build' / 'PARTIAL.MAP').read_text(encoding='cp437')
        public = {int(off, 16): name for off, name in
                  re.findall(r'417F:([0-9A-F]{4}) +(\S+::[^ (]+)', symbols)}
        self.assertEqual(sorted(public), entries)
        self.assertEqual(public[0x510], 'tstringref::tstringref')
        self.assertEqual(public[0x755], 'tstringref::splice')
        # new.cpp and xmsg.cpp call the constructors and destructor.
        # TLINK relaxes calls within _TEXTC.
        calls = [(site, off) for site, seg, off in self.image.calls() if seg == 0x417f]
        self.assertEqual(calls, [
            (0x728d, 0xd3), (0x72a9, 0x2c2), (0xb00b, 5), (0xb0b1, 5),
            (0xb119, 0x2c2), (0xb1e2, 0x2c2), (0xb205, 5),
        ])
        self.assertEqual(check_ordered_range(self.image, linked, 'string support',
                                             0xf26a, 0xf532), (712, 31))
        ds = base + self.image.segments[83].base
        self.assertEqual(linked[ds+0x6138:ds+0x619e],
                         pack('<6H', 1, 0, 1, 63, 64, 63) + b'String reference out of range\0'*3)

    def test_cross_segment_relocations(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        check_relocation_order(self.image, linked)
        # The last draw_leaf fixup is immediately followed by the two
        # VQT callbacks in DGROUP. Swap across this boundary so that
        # each segment taken separately still has the right order.
        records = list(relocation_records(linked))
        index = records.index((0x57e, 0x3ad7))
        self.assertEqual(records[index+1:index+3], [(0x58fa, 0x45d5), (0x58fe, 0x45d5)])
        pos = word(linked, 24) + 4*index
        linked[pos:pos+8] = linked[pos+4:pos+8] + linked[pos:pos+4]
        check_segment(self.image, linked, 25)
        check_segment(self.image, linked, 83)
        with self.assertRaisesRegex(ValueError, 'order differs across segments'):
            check_relocation_order(self.image, linked)

    def test_reordered_relocations(self):
        original = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        table = word(original, 24)
        for index, paragraph in [(0, 0), (1, 0x0a1f), (2, 0x0a83), (4, 0x0add), (8, 0x1436),
                                 (9, 0x1562), (10, 0x1a31),
                                 (11, 0x1fad), (13, 0x226e), (14, 0x2354),
                                 (16, 0x2f91), (17, 0x3087), (18, 0x30fc), (19, 0x336b),
                                 (20, 0x33d1), (21, 0x35e3), (22, 0x36a0), (23, 0x3908),
                                 (24, 0x3a7f), (25, 0x3ad7), (26, 0x3c60), (29, 0x405a),
                                 (30, 0x417f), (31, 0x422b), (35, 0x444a), (42, 0x44d7),
                                 (47, 0x44f1), (83, 0x45d5)]:
            with self.subTest(index=index):
                linked = bytearray(original)
                sites = [table + i*4 for i, (_, para) in enumerate(relocation_records(linked))
                         if para == paragraph]
                a, b = sites[-2:]
                linked[a:a+4], linked[b:b+4] = linked[b:b+4], linked[a:a+4]
                with self.assertRaisesRegex(ValueError, 'relocation encoding or order'):
                    check_segment(self.image, linked, index)

    def test_segment_boundaries(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        base = word(linked, 8) * 16
        for index, paragraph, first, last in [
            (0, '0000', 0x5400, 0xf5f5),
            (1, '0A1F', 0xf5f6, 0xfc30),
            (2, '0A83', 0xfc31, 0xff24),
            (3, '0AB2', 0xff25, 0x101d5),
            (4, '0ADD', 0x101d6, 0x185d3),
            (7, '1426', 0x1966a, 0x19765),
            (9, '1562', 0x1aa22, 0x1f716),
            (10, '1A31', 0x1f717, 0x24ed5),
            (11, '1FAD', 0x24ed6, 0x265b8),
            (12, '211B', 0x265ba, 0x27ae3),
            (13, '226E', 0x27ae4, 0x28942),
            (14, '2354', 0x28943, 0x34d10),
            (16, '2F91', 0x34d12, 0x35c64),
            (17, '3087', 0x35c70, 0x363cb),
            (18, '30FC', 0x363cc, 0x38ab6),
            (19, '336B', 0x38ab7, 0x39115),
            (20, '33D1', 0x39116, 0x3b232),
            (21, '35E3', 0x3b233, 0x3be06),
            (22, '36A0', 0x3be07, 0x3e489),
            (23, '3908', 0x3e48a, 0x3fbfd),
            (24, '3A7F', 0x3fbfe, 0x4017e),
            (25, '3AD7', 0x4017f, 0x41a06),
            (26, '3C60', 0x41a08, 0x459a0),
            (29, '405A', 0x459a2, 0x46bf4),
            (30, '417F', 0x46bf5, 0x476a1),
            (31, '422B', 0x476b0, 0x487f7),
            (32, '4340', 0x48800, 0x4980f),
            (33, '4441', 0x49810, 0x4988e),
            (34, '4449', 0x49890, 0x4989d),
            (35, '444A', 0x498a0, 0x49cab),
            (36, '448B', 0x49cb0, 0x49cbd),
            (37, '448C', 0x49cc0, 0x4a133),
            (38, '44D4', 0x4a140, 0x4a159),
            (39, '44D6', 0x4a160, 0x4a163),
            (42, '44D7', 0x4a170, 0x4a60f),
            (43, '44E8', 0x4a280, 0x4a29d),
            (44, '44EA', 0x4a2a0, 0x4a2af),
            (45, '44EB', 0x4a2b0, 0x4a2bf),
            (46, '44EC', 0x4a2c0, 0x4a30f),
            (47, '44F1', 0x4a310, 0x4a60f),
            (49, '4521', 0x4a610, 0x4a69d),
            (50, '452A', 0x4a6a0, 0x4a719),
            (51, '4532', 0x4a720, 0x4a75d),
            (52, '4536', 0x4a760, 0x4a798),
            (53, '453A', 0x4a7a0, 0x4a800),
            (54, '4541', 0x4a810, 0x4a852),
            (55, '4546', 0x4a860, 0x4a8d4),
            (56, '454E', 0x4a8e0, 0x4a918),
            (57, '4552', 0x4a920, 0x4a949),
            (58, '4555', 0x4a950, 0x4a983),
            (59, '4559', 0x4a990, 0x4a9c3),
            (60, '455D', 0x4a9d0, 0x4aa2b),
            (61, '4563', 0x4aa30, 0x4aa72),
            (62, '4568', 0x4aa80, 0x4aaa9),
            (63, '456B', 0x4aab0, 0x4aafc),
            (64, '4570', 0x4ab00, 0x4ab8d),
            (65, '4579', 0x4ab90, 0x4ac04),
            (66, '4581', 0x4ac10, 0x4ac34),
            (67, '4584', 0x4ac40, 0x4ace1),
            (68, '458F', 0x4acf0, 0x4ad1e),
            (69, '4592', 0x4ad20, 0x4ad6c),
            (70, '4597', 0x4ad70, 0x4adfd),
            (71, '45A0', 0x4ae00, 0x4ae29),
            (72, '45A3', 0x4ae30, 0x4ae5e),
            (73, '45A6', 0x4ae60, 0x4ae9d),
            (74, '45AA', 0x4aea0, 0x4aec9),
            (75, '45AD', 0x4aed0, 0x4af03),
            (76, '45B1', 0x4af10, 0x4af3e),
            (77, '45B4', 0x4af40, 0x4af64),
            (78, '45B7', 0x4af70, 0x4afa8),
            (79, '45BB', 0x4afb0, 0x4afd9),
            (80, '45BE', 0x4afe0, 0x4b00e),
            (81, '45C1', 0x4b010, 0x4b034),
            (82, '45C4', 0x4b040, 0x4b145),
            (83, '45D5', 0x4b150, 0x541bb),
            (84, '4BEE', 0x512ee, 0x512ef),
            (85, '4BEF', 0x512f0, 0x512f5),
            (87, '4BEF', 0x512f6, 0x51325),
            (89, '4BF2', 0x51326, 0x51331),
            (91, '4BF3', 0x51332, 0x541bb),
            (93, '4EDC', 0x541c0, 0x5423f),
        ]:
            for offset in (first, last):
                with self.subTest(index=index, offset=offset):
                    site = base + offset - self.image.header
                    linked[site] ^= 1
                    with self.assertRaisesRegex(ValueError, f'{paragraph} at {offset:#x}'):
                        check_segment(self.image, linked, index)
                    linked[site] ^= 1

    def test_compare(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        ranges = [('main', 0x19766, 0x1980f)]
        compare(self.image, linked, ranges)
        site = word(linked, 8) * 16 + 0x19766 - self.image.header
        linked[site] ^= 1
        with self.assertRaisesRegex(ValueError, 'main at 0x19766'):
            compare(self.image, linked, ranges)
        linked[site] ^= 1
        shifted = linked[:site] + b'\0' + linked[site:]
        with self.assertRaisesRegex(ValueError, 'main at 0x19766'):
            compare(self.image, shifted, ranges)
        linked[6:8] = b'\0\0'
        with self.assertRaisesRegex(ValueError, 'relocation differs'):
            compare(self.image, linked, ranges)


if __name__ == '__main__':
    unittest.main()
