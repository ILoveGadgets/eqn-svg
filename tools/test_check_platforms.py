"""Tests for check_platforms.py, each against a fake `cargo` on PATH."""
import json, os, stat, subprocess, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(HERE, "check_platforms.py")

# The fake cargo behaves by the target named after `--target`; it logs its arguments and
# the environment variables the tool must set.
FAKE = r'''#!/bin/sh
echo "$@ MIRIFLAGS=$MIRIFLAGS SAMPLE=$EQN_SNAPSHOT_SAMPLE FSAMPLE=$FIGURE_SAMPLE" >> "$FAKE_LOG"
while [ $# -gt 0 ]; do
  if [ "$1" = "--target" ]; then t="$2"; fi
  if [ "$1" = "-p" ]; then pkg="$2"; fi
  if [ "$1" = "--test" ]; then bin="$2"; fi
  shift
done
# figure-base runs three tests and reports its rows as "math rows" and "format rows";
# eqn-svg's snapshots run two and report "cases".
case "$bin" in
  determinism) rows="checked 3 of 600 math rows
checked 2 of 400 format rows"; passed="test result: ok. 3 passed" ;;
  *) rows="checked 5 of 1088 cases"; passed="test result: ok. 2 passed" ;;
esac
case "$t" in
  slow-*) echo "unsupported operation: would be a skip" >&2; exit 124 ;;
  killed-*) echo "unsupported operation: would be a skip" >&2; exit 137 ;;
  good-*) [ -n "$FAKE_NOCHECK" ] || echo "$rows" >&2; echo "$passed" ; exit 0 ;;
  half-*) echo "$rows" >&2
          if [ "$pkg" = figure-base ]; then echo "test result: ok. 2 passed"; else echo "$passed"; fi
          exit 0 ;;
  skipfb-*) if [ "$pkg" = figure-base ]; then echo "error[E0463]: can't find crate for \`std\`" >&2; exit 101; fi
            echo "$rows" >&2; echo "$passed"; exit 0 ;;
  skipsn-*) if [ "$pkg" = eqn-svg ]; then echo "error[E0463]: can't find crate for \`std\`" >&2; exit 101; fi
            echo "$rows" >&2; echo "$passed"; exit 0 ;;
  nofbrows-*) [ "$pkg" = figure-base ] || echo "$rows" >&2; echo "$passed"; exit 0 ;;
  fbnofmt-*) if [ "$pkg" = figure-base ]; then echo "checked 3 of 600 math rows" >&2; else echo "$rows" >&2; fi
             echo "$passed"; exit 0 ;;
  fbzero-*) if [ "$pkg" = figure-base ]; then echo "checked 3 of 600 math rows" >&2; echo "checked 0 of 400 format rows" >&2
            else echo "$rows" >&2; fi
            echo "$passed"; exit 0 ;;
  fbctl-*) if [ "$pkg" = figure-base ]; then printf 'fb boom \033[2J\001 x\n' >&2; echo "test result: FAILED. 0 passed; 3 failed"; exit 101; fi
           echo "$rows" >&2; echo "$passed"; exit 0 ;;
  fbzeromath-*) if [ "$pkg" = figure-base ]; then echo "checked 0 of 600 math rows" >&2; echo "checked 2 of 400 format rows" >&2
                else echo "$rows" >&2; fi
                echo "$passed"; exit 0 ;;
  bad-*) echo "digest mismatch in case 5.1" >&2; echo "test result: FAILED. 1 passed; 1 failed"; exit 101 ;;
  nostd-*) echo "error[E0463]: can't find crate for \`std\`" >&2; exit 101 ;;
  ctl-*) printf 'boom \033[2J\001 x\n' >&2; echo "test result: FAILED. 0 passed; 1 failed"; exit 101 ;;
  zero-*) echo "checked 0 of 1088 cases" >&2; echo "test result: ok. 2 passed"; exit 0 ;;
  none-*) echo "running 0 tests"; echo "test result: ok. 0 passed"; exit 0 ;;
  quiet-*) echo "test result: ok. 2 passed"; exit 0 ;;
esac
exit 101
'''

# The fake wrappers log their own arguments, up to the command, then run it.
FAKE_SYSTEMD_RUN = r'''#!/bin/sh
args=""
while [ $# -gt 0 ]; do
  case "$1" in
    -p) args="$args $1 $2"; shift 2 ;;
    -*) args="$args $1"; shift ;;
    *) break ;;
  esac
done
echo "systemd-run$args" >> "$FAKE_WRAP_LOG"
exec "$@"
'''
FAKE_TIMEOUT = r'''#!/bin/sh
echo "timeout $1 $2 $3" >> "$FAKE_WRAP_LOG"
shift 3
exec "$@"
'''


class Platforms(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        bindir = os.path.join(self.tmp.name, "bin")
        os.mkdir(bindir)
        for name, text in (("cargo", FAKE), ("systemd-run", FAKE_SYSTEMD_RUN),
                           ("timeout", FAKE_TIMEOUT)):
            path = os.path.join(bindir, name)
            with open(path, "w") as f:
                f.write(text)
            os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR)
        self.log = os.path.join(self.tmp.name, "log")
        self.wrap_log = os.path.join(self.tmp.name, "wrap")
        self.env = {"PATH": bindir + os.pathsep + "/usr/bin:/bin", "FAKE_LOG": self.log,
                    "FAKE_WRAP_LOG": self.wrap_log}

    def run_tool(self, *args):
        return subprocess.run([sys.executable, "-I", TOOL, *args], capture_output=True,
                              text=True, env=self.env)

    def test_pass_fail_skip_summary(self):
        r = self.run_tool("--target", "good-a", "--target", "bad-b", "--target", "nostd-c")
        self.assertEqual(r.returncode, 1, r.stdout + r.stderr)
        self.assertIn("good-a: pass", r.stdout)
        self.assertIn("bad-b: fail", r.stdout)
        self.assertIn("nostd-c: skipped: can't find crate for `std`", r.stdout)

    def test_all_skipped_is_not_success(self):
        r = self.run_tool("--target", "nostd-a", "--target", "nostd-b")
        self.assertEqual(r.returncode, 1)
        self.assertIn("no target ran", r.stdout + r.stderr)

    def test_pass_and_skip_is_success(self):
        r = self.run_tool("--target", "good-a", "--target", "nostd-b")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)

    def test_a_pass_that_checked_nothing_is_a_failure(self):
        r = self.run_tool("--target", "quiet-a")
        self.assertEqual(r.returncode, 1)
        self.assertIn("quiet-a: fail", r.stdout)

    def test_checking_zero_cases_is_a_failure(self):
        r = self.run_tool("--target", "zero-a")
        self.assertEqual(r.returncode, 1)
        self.assertIn("zero-a: fail", r.stdout)

    def test_running_zero_tests_is_a_failure(self):
        for sample in ("200", "1"):
            r = self.run_tool("--target", "none-a", "--sample", sample)
            self.assertEqual(r.returncode, 1, sample)
            self.assertIn("none-a: fail", r.stdout)

    def test_sample_one_passes_without_a_checked_line(self):
        self.env["FAKE_NOCHECK"] = "1"
        r = self.run_tool("--target", "good-a", "--sample", "1")
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn("Snapshot and determinism suites under Miri, every row:", r.stdout)

    def test_environment_and_command(self):
        r = self.run_tool("--target", "good-a", "--sample", "7")
        self.assertEqual(r.returncode, 0)
        self.assertIn("Snapshot and determinism suites under Miri, one row in 7:", r.stdout)
        with open(self.log) as f:
            line = f.read()
        self.assertIn("+nightly miri test -p eqn-svg --target good-a --test snapshots", line)
        self.assertIn("corpus_snapshots_match diagnostics_match", line)
        self.assertIn("+nightly miri test -p figure-base --target good-a --test determinism", line)
        self.assertIn("math_vectors_match prng_known_answers format_vectors_match", line)
        self.assertEqual(line.count("MIRIFLAGS=-Zmiri-disable-isolation"), 2)
        self.assertEqual(line.count(" SAMPLE=7"), 2)
        self.assertEqual(line.count("FSAMPLE=7"), 2)

    def test_each_suite_runs_in_a_memory_limited_scope_under_a_time_limit(self):
        r = self.run_tool("--target", "good-a", "--timeout", "99")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        with open(self.wrap_log) as f:
            lines = f.read().splitlines()
        self.assertEqual(lines, [
            "systemd-run --user --scope -q -p MemoryMax=6G -p MemorySwapMax=0",
            "timeout -k 10 99",
        ] * 2)

    def test_a_suite_killed_by_its_time_limit_fails(self):
        r = self.run_tool("--target", "slow-a", "--timeout", "5")
        self.assertEqual(r.returncode, 1)
        self.assertIn("slow-a: fail", r.stdout)
        self.assertIn("timed out after 5 seconds", r.stdout)
        self.assertNotIn("killed", r.stdout)

    def test_a_suite_killed_is_named_as_killed_not_only_timed_out(self):
        r = self.run_tool("--target", "killed-a", "--timeout", "5")
        self.assertEqual(r.returncode, 1)
        self.assertIn("killed-a: fail", r.stdout)
        self.assertIn("timed out or killed (exit 137, e.g. MemoryMax)", r.stdout)

    def test_a_target_passes_only_when_both_suites_pass(self):
        r = self.run_tool("--target", "good-a")
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn("eqn-svg/snapshots: pass", r.stdout)
        self.assertIn("figure-base/determinism: pass", r.stdout)
        self.assertIn("5 of 1000 rows", r.stdout)

    def test_a_short_figure_base_suite_fails_and_is_named(self):
        r = self.run_tool("--target", "half-a")
        self.assertEqual(r.returncode, 1)
        self.assertIn("half-a: fail", r.stdout)
        self.assertIn("suite figure-base/determinism failed", r.stdout)
        self.assertIn("not all 3 tests ran", r.stdout)

    def test_a_skip_in_either_suite_skips_the_target(self):
        for t in ("skipfb-a", "skipsn-a"):
            r = self.run_tool("--target", t, "--target", "good-b")
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertIn(f"{t}: skipped: can't find crate for `std`", r.stdout)
            self.assertIn("1 passed, 0 failed, 1 skipped", r.stdout)

    def test_a_sampled_figure_base_suite_must_say_how_many_rows(self):
        r = self.run_tool("--target", "nofbrows-a")
        self.assertEqual(r.returncode, 1)
        self.assertIn("nofbrows-a: fail", r.stdout)
        self.assertIn("suite figure-base/determinism failed", r.stdout)

    def test_a_figure_base_test_that_checked_no_row_fails(self):
        r = self.run_tool("--target", "fbzero-a")
        self.assertEqual(r.returncode, 1)
        self.assertIn("suite figure-base/determinism failed", r.stdout)
        self.assertIn("a test checked no row", r.stdout)

    def test_a_figure_base_test_without_its_checked_line_fails(self):
        r = self.run_tool("--target", "fbnofmt-a")
        self.assertEqual(r.returncode, 1)
        self.assertIn("suite figure-base/determinism failed", r.stdout)
        self.assertIn("not exactly one \"checked\" line of format rows", r.stdout)

    def test_a_failed_first_suite_skips_the_second(self):
        r = self.run_tool("--target", "bad-a", "--json")
        self.assertEqual(r.returncode, 1)
        t = json.loads(r.stdout)["targets"][0]
        self.assertEqual(t["result"], "fail")
        self.assertEqual([u["suite"] for u in t["suites"]], ["eqn-svg/snapshots"])
        with open(self.log) as f:
            lines = f.read().splitlines()
        self.assertEqual(len(lines), 1)
        self.assertNotIn("figure-base", lines[0])
        r = self.run_tool("--target", "bad-a")
        self.assertIn("suite eqn-svg/snapshots failed", r.stdout)
        self.assertNotIn("figure-base/determinism", r.stdout)

    def test_a_figure_base_failure_is_pictured_and_named(self):
        r = self.run_tool("--target", "fbctl-a")
        self.assertEqual(r.returncode, 1)
        for c in "\x1b\x01":
            self.assertNotIn(c, r.stdout + r.stderr)
        self.assertIn("suite figure-base/determinism failed", r.stdout)
        self.assertIn("␛", r.stdout)
        r = self.run_tool("--target", "fbctl-a", "--json")
        for c in "\x1b\x01":
            self.assertNotIn(c, r.stdout + r.stderr)
        detail = json.loads(r.stdout)["targets"][0]["detail"]
        self.assertIn("fb boom \x1b[2J\x01 x", detail)

    def test_a_figure_base_test_that_checked_zero_math_rows_fails(self):
        r = self.run_tool("--target", "fbzeromath-a")
        self.assertEqual(r.returncode, 1)
        self.assertIn("suite figure-base/determinism failed", r.stdout)
        self.assertIn("a test checked no row", r.stdout)

    def test_default_sample_and_targets(self):
        self.run_tool("--target", "good-a")
        with open(self.log) as f:
            self.assertIn("SAMPLE=200", f.read())

    def test_json(self):
        r = self.run_tool("--target", "good-a", "--target", "nostd-b", "--json")
        data = json.loads(r.stdout)
        self.assertEqual([t["target"] for t in data["targets"]], ["good-a", "nostd-b"])
        self.assertEqual(data["targets"][0]["result"], "pass")
        self.assertEqual([u["suite"] for u in data["targets"][0]["suites"]],
                         ["eqn-svg/snapshots", "figure-base/determinism"])
        self.assertEqual(data["targets"][0]["suites"][1]["checked"], 5)
        self.assertTrue(data["targets"][1]["result"].startswith("skipped: "))

    def test_usage_error_is_2(self):
        self.assertEqual(self.run_tool("--sample", "0").returncode, 2)
        self.assertEqual(self.run_tool("--bogus").returncode, 2)

    def test_control_chars_in_cargo_output_are_pictured(self):
        r = self.run_tool("--target", "ctl-a")
        self.assertEqual(r.returncode, 1)
        for c in "\x1b\x01":
            self.assertNotIn(c, r.stdout + r.stderr)
        self.assertIn("␛", r.stdout + r.stderr)
        # In the JSON report they are escaped instead: none reaches the terminal raw,
        # and `detail` decodes to the output as it was.
        r = self.run_tool("--target", "ctl-a", "--json")
        self.assertEqual(r.returncode, 1)
        for c in "\x1b\x01":
            self.assertNotIn(c, r.stdout + r.stderr)
        self.assertIn("\\u001b", r.stdout)
        detail = json.loads(r.stdout)["targets"][0]["detail"]
        self.assertIn("\x1b[2J\x01", detail)

    def test_control_chars_in_a_target_name_are_pictured(self):
        r = self.run_tool("--target", "good-\x1b[2J")
        self.assertNotIn("\x1b", r.stdout + r.stderr)


if __name__ == "__main__":
    unittest.main()
