import unittest
from pack_modes_c import ReplayScreen


class ReplayTests(unittest.TestCase):
    def test_erased_wide_stub_is_a_blank_without_losing_the_remaining_row(self):
        screen = ReplayScreen(4, 1)
        screen.buffer[0][0] = screen.default_char._replace(data='')
        screen.buffer[0][1] = screen.default_char._replace(data='A')
        self.assertEqual(screen.display, [' A  '])

    def test_ordinary_wide_glyph_keeps_its_original_display_width(self):
        screen = ReplayScreen(4, 1)
        screen.draw('界A')
        self.assertEqual(screen.display, ['界A '])


if __name__ == '__main__':
    unittest.main()
