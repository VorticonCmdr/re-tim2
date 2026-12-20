"""Regression checks for the installed target and the partial link verifier."""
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

    def test_complete_main_segment(self):
        seg = self.image.segments[8]
        self.assertEqual((seg.paragraph, seg.start, seg.end), (0x1436, 6, 0x12c2))
        self.assertNotIn(8, CODE)
        cursor = self.image.header + seg.base + seg.start
        for _, first, last in UNITS[8][1]:
            self.assertEqual(first, cursor)
            cursor = last
        self.assertEqual(cursor, self.image.header + seg.base + seg.end)
        linked = (ROOT / 'build' / 'PARTIAL.EXE').read_bytes()
        self.assertEqual(check_segment(self.image, linked, 8), (4796, 182))

    def test_reordered_relocations(self):
        linked = bytearray((ROOT / 'build' / 'PARTIAL.EXE').read_bytes())
        table = word(linked, 24)
        sites = [table + i*4 for i, (_, para) in enumerate(relocation_records(linked))
                 if para == 0x1436]
        a, b = sites[:2]
        linked[a:a+4], linked[b:b+4] = linked[b:b+4], linked[a:a+4]
        with self.assertRaisesRegex(ValueError, 'relocation encoding or order'):
            check_segment(self.image, linked, 8)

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
