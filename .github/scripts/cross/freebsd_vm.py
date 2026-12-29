import argparse
import os
import re
import secrets
import subprocess
import sys
import threading
import time

PANIC = re.compile(r"^panic: .*$", re.MULTILINE)


class Console:
    def __init__(self, process):
        self.process = process
        self.text = ""
        self.lock = threading.Lock()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        while chunk := os.read(self.process.stdout.fileno(), 4096):
            text = chunk.decode("utf-8", "replace").replace("\r", "")
            sys.stdout.write(text)
            sys.stdout.flush()
            with self.lock:
                self.text += text

    def wait(self, pattern, limit):
        deadline = time.monotonic() + limit
        while time.monotonic() < deadline:
            with self.lock:
                if panic := PANIC.search(self.text):
                    raise SystemExit(f"the kernel panicked: {panic[0]}")
                if found := re.search(pattern, self.text):
                    self.text = self.text[found.end():]
                    return found
            if self.process.poll() is not None:
                raise SystemExit(f"the machine stopped before {pattern!r}")
            time.sleep(0.2)
        raise SystemExit(f"{pattern!r} not seen within {limit} s")

    def send(self, line):
        for character in line + "\r":
            self.process.stdin.write(character.encode())
            self.process.stdin.flush()
            time.sleep(0.02)


def machine(image, payload):
    line = [
        "qemu-system-x86_64", "-machine", "q35", "-m", "2048", "-smp", "2", "-snapshot",
        "-nographic", "-monitor", "none", "-nic", "none",
        "-drive", f"file={image},if=virtio",
        "-drive", f"file={payload},if=virtio,format=raw,readonly=on",
    ]
    if os.access("/dev/kvm", os.W_OK):
        line += ["-enable-kvm", "-cpu", "host"]
    return line


def retype(console, line, started, tries=5):
    for _ in range(tries):
        console.send(line)
        if console.wait(rf"({started})|unknown command|not found", 60)[1]:
            return
    raise SystemExit(f"the loader did not take {line!r} in {tries} tries")


def boot(console, limit):
    console.wait(r"Autoboot in \d+ seconds", limit)
    console.send("3")
    console.wait(r"OK ", 60)
    console.send("set console=comconsole")
    console.wait(r"OK ", 30)
    retype(console, "boot", r"Loading kernel")
    console.wait(r"login: ", limit)
    console.send("root")
    console.wait(r"root@[^\n]*[#:] ", 120)


def main():
    parser = argparse.ArgumentParser(description="Run a script in a throwaway FreeBSD machine and exit with its status.")
    parser.add_argument("--image", required=True)
    parser.add_argument("--payload", required=True, help="tar archive, unpacked at / in the machine")
    parser.add_argument("--script", required=True, help="path of the script in the machine")
    parser.add_argument("--limit", type=int, default=420)
    arguments = parser.parse_args()
    process = subprocess.Popen(machine(arguments.image, arguments.payload), stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    console = Console(process)
    marker = secrets.token_hex(16)
    try:
        boot(console, arguments.limit)
        console.send(f"sh -c 'tar -x -f /dev/vtbd1 -C / && sh {arguments.script}; echo {marker}=$?' < /dev/null 2>&1 | cat")
        status = int(console.wait(rf"{marker}=(\d+)\s", arguments.limit)[1])
    finally:
        process.kill()
        process.wait()
    return status


if __name__ == "__main__":
    sys.exit(main())
