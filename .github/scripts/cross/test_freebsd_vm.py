import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

DRIVER = Path(__file__).with_name("freebsd_vm.py")
MACHINE = r'''#!/usr/bin/env python3
import os, re, sys, time

mode = os.environ["MODE"]


def say(text):
    sys.stdout.write(text)
    sys.stdout.flush()


def line():
    typed = ""
    while (character := sys.stdin.read(1)) != "\r":
        if not character:
            sys.exit(0)
        typed += character
    return typed


if mode == "stopped":
    sys.exit(0)
say("Autoboot in 9 seconds")
line()
say("\r\nOK ")
line()
say("\r\nOK ")
for loss in range(2 if mode == "lossy" else 0):
    line()
    say("unknown command\r\nOK ")
assert line() == "boot"
say("Loading kernel\r\n")
if mode == "panic":
    say("panic: planted\r\n")
    time.sleep(30)
say("login: ")
line()
say("\r\nroot@freebsd:~ # ")
command = line()
if mode == "silent":
    time.sleep(30)
marker = re.search(r"echo (\S+)=", command)[1]
say("ARIANE-EXIT=0\r\nEXIT=0\r\n")
say(f"{marker}={os.environ.get('CODE', '0')}\r\n")
time.sleep(30)
'''


class FreebsdMachine(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        program = Path(folder.name) / "qemu-system-x86_64"
        program.write_text(MACHINE, encoding="utf-8")
        program.chmod(0o755)
        self.path = f"{folder.name}:{os.environ['PATH']}"

    def drive(self, mode, code="0", limit="20"):
        done = subprocess.run(
            [sys.executable, "-B", str(DRIVER), "--image", "i", "--payload", "p", "--script", "/s", "--limit", limit],
            env=os.environ | {"PATH": self.path, "MODE": mode, "CODE": code},
            capture_output=True, text=True, timeout=25, check=False, stdin=subprocess.DEVNULL,
        )
        return done.returncode, done.stderr

    def test_the_status_of_the_script_is_returned(self):
        for code in ("0", "7", "101"):
            with self.subTest(code=code):
                self.assertEqual(self.drive("plain", code)[0], int(code))

    def test_a_program_cannot_write_the_status_itself(self):
        self.assertEqual(self.drive("plain", "7")[0], 7)

    def test_a_lost_character_is_typed_again(self):
        self.assertEqual(self.drive("lossy")[0], 0)

    def test_a_machine_that_stops_panics_or_says_nothing_fails(self):
        for mode, cause in (("stopped", "stopped before"), ("panic", "panicked"), ("silent", "not seen within")):
            with self.subTest(mode=mode):
                code, error = self.drive(mode, limit="3")
                self.assertEqual(code, 1)
                self.assertIn(cause, error)


if __name__ == "__main__":
    unittest.main()
