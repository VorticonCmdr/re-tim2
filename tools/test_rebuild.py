"""Regression checks for the installed target and the partial link verifier."""
import unittest

from rebuild import compare
from tim2 import Image, ROOT, word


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
