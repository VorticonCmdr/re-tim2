"""Regression checks for the installed target and the partial link verifier."""
import re
import unittest

from layout import CODE, UNITS
from rebuild import check_segment, compare
from tim2 import Image, ROOT, relocation_records, word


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
            (8, (0x1436, 6, 0x12c2), (4796, 182)),
            (9, (0x1562, 2, 0x4cf7), (19701, 181)),
        ]:
            with self.subTest(index=index):
                seg = self.image.segments[index]
                self.assertEqual((seg.paragraph, seg.start, seg.end), bounds)
                self.assertNotIn(index, CODE)
                cursor = self.image.header + seg.base + seg.start
                for _, first, last in UNITS[index][1]:
                    self.assertEqual(first, cursor)
                    cursor = last
                self.assertEqual(cursor, self.image.header + seg.base + seg.end)
                self.assertEqual(check_segment(self.image, linked, index), expected)

    def test_field_functions(self):
        # TLINK lists each public twice, by name and by address.
        symbols = (ROOT / 'build' / 'PARTIAL.MAP').read_text(encoding='cp437')
        entries = {int(off, 16): name for off, name in
                   re.findall(r'1562:([0-9A-F]{4}) +_(\w+)', symbols)}
        # Every function here has the Borland push bp / mov bp,sp prologue.
        field = self.image.data[0x1aa20:0x1f717]
        prologues = {m.start() for m in re.finditer(b'\x55\x8b\xec', field)}
        self.assertEqual(len(entries), 74)
        self.assertEqual(entries.keys(), prologues)
        for offset, name in [
            (0x0002, 'POLL_INPUT'), (0x03bb, 'PRESENT_FRAME'),
            (0x0503, 'DRAW_FIELD'), (0x0767, 'FINISH_FRAME'),
            (0x08fb, 'INIT_REGIONS'), (0x0949, 'CLOSE_REGIONS'),
            (0x0994, 'MARK_CONNECTIONS'), (0x1013, 'MARK_PART'),
            (0x209d, 'DRAW_PREVIEW'), (0x3678, 'UPDATE_JOINTS'),
        ]:
            self.assertEqual(entries[offset], name)

    def test_reordered_relocations(self):
        original = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        table = word(original, 24)
        for index, paragraph in [(8, 0x1436), (9, 0x1562)]:
            with self.subTest(index=index):
                linked = bytearray(original)
                sites = [table + i*4 for i, (_, para) in enumerate(relocation_records(linked))
                         if para == paragraph]
                a, b = sites[-2:]
                linked[a:a+4], linked[b:b+4] = linked[b:b+4], linked[a:a+4]
                with self.assertRaisesRegex(ValueError, 'relocation encoding or order'):
                    check_segment(self.image, linked, index)

    def test_field_last_byte(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        linked[word(linked, 8)*16 + 0x1f716 - self.image.header] ^= 1
        with self.assertRaisesRegex(ValueError, '1562 at 0x1f716'):
            check_segment(self.image, linked, 9)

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
