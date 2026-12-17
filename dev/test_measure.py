import unittest

from measure import failed_run, how_it_ended


class HowItEndedTest(unittest.TestCase):
    def test_a_run_killed_by_a_signal_names_it(self):
        self.assertEqual(how_it_ended(-11), "was killed by SIGSEGV")

    def test_an_unknown_signal_is_its_number(self):
        self.assertEqual(how_it_ended(-200), "was killed by signal 200")

    def test_a_windows_crash_is_its_status_in_hex(self):
        self.assertEqual(how_it_ended(0xC0000005), "exited with 0xc0000005")

    def test_an_error_exit_is_its_code(self):
        self.assertEqual(how_it_ended(101), "exited with code 101")
        self.assertEqual(how_it_ended(255), "exited with code 255")
        self.assertEqual(how_it_ended(256), "exited with 0x100", "past any POSIX status")

    def test_a_clean_exit_without_the_report_says_so(self):
        self.assertEqual(how_it_ended(0), "exited without its report")


class FailedRunTest(unittest.TestCase):
    def test_a_failed_run_says_how_it_ended_then_shows_its_output_and_log(self):
        self.assertEqual(
            failed_run(1, "partial\n", "INFO price check\n"),
            "measuring run exited with code 1.\n"
            "The end of its output:\npartial\n\n"
            "The end of its log:\nINFO price check\n",
        )

    def test_empty_output_is_left_out(self):
        self.assertEqual(
            failed_run(-11, "", "INFO overlay opened\n"),
            "measuring run was killed by SIGSEGV.\n"
            "The end of its log:\nINFO overlay opened\n",
        )

    def test_only_the_end_of_a_long_log_is_shown(self):
        self.assertTrue(failed_run(0, "", "x" * 5000).endswith("log:\n" + "x" * 2000))


if __name__ == "__main__":
    unittest.main()
