import unittest
from pack_modes_c import ReplayScreen
from modes_c import Journey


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


class ExitTests(unittest.TestCase):
    def test_quit_telemetry_alone_does_not_prove_process_exit(self):
        journey = object.__new__(Journey)
        dead = False
        def tm(*args):
            if args[-1] == '#{pane_dead}':
                return '1' if dead else '0'
            return '0' if dead else ''
        def wait(predicate, label, timeout):
            nonlocal dead
            self.assertFalse(predicate({'quit': True}, ''))
            dead = True
            self.assertTrue(predicate({'quit': True}, ''))
        journey.tm = tm
        journey.wait = wait
        self.assertEqual(journey.wait_for_exit(), '0')


if __name__ == '__main__':
    unittest.main()
