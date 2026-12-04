"""Smoke test of the explorer in a pseudo-terminal (spec 18 §7): starts tmdu on a folder, sends
scripted keys, and checks that it draws, exits cleanly with code 0, and restores the terminal.
Linux and macOS only (Python's pty module).

usage: explorer-smoke.py TMDU FOLDER
"""

import os
import pty
import select
import struct
import sys
import termios
import fcntl
import time

TMDU, FOLDER = sys.argv[1], sys.argv[2]
KEYS = ["j", "\r", "\x7f", "s", "+", "+", "-", "s", "c", "?", "x", "v", "v", "v", "a", "\x1b[B", "q"]


def fail(message, output=b""):
    print(f"explorer smoke test failed: {message}")
    if output:
        print("last output:", output[-400:])
    sys.exit(1)


pid, fd = pty.fork()
if pid == 0:
    os.environ["TERM"] = "xterm-256color"
    os.environ["COLORTERM"] = "truecolor"
    os.execv(TMDU, [TMDU, FOLDER])
fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", 30, 100, 0, 0))
cooked = termios.tcgetattr(fd)[3]

output = bytearray()


def read_for(seconds, until=None):
    end = time.time() + seconds
    while time.time() < end:
        ready, _, _ = select.select([fd], [], [], max(0.0, end - time.time()))
        if not ready:
            continue
        try:
            data = os.read(fd, 65536)
        except OSError:
            return False
        if not data:
            return False
        output.extend(data)
        if until is not None and until in output:
            return True
    return until is None


if not read_for(15, b"q quit"):
    fail("no explorer frame within 15 seconds", bytes(output))
raw = termios.tcgetattr(fd)[3]
if raw & termios.ICANON:
    fail("the terminal is not in raw mode while the explorer runs")
for key in KEYS:
    os.write(fd, key.encode())
    read_for(0.3)
read_for(5)

deadline = time.time() + 10
status = None
while time.time() < deadline:
    done, status = os.waitpid(pid, os.WNOHANG)
    if done:
        break
    time.sleep(0.1)
else:
    os.kill(pid, 9)
    fail("tmdu did not exit after q", bytes(output))

if not os.WIFEXITED(status) or os.WEXITSTATUS(status) != 0:
    fail(f"tmdu exited with status {status}", bytes(output))
text = bytes(output)
for needle, what in [
    (b"\x1b[?1049h", "enter the alternate screen"),
    (b"\x1b[?1049l", "leave the alternate screen"),
    (b"\x1b[?25h", "show the cursor again"),
    (b"\x1b[?1000l", "turn mouse reporting off"),
    (b"Keys in the explorer", "show the help overlay"),
]:
    if needle not in text:
        fail(f"tmdu did not {what}", text)
if text.rindex(b"\x1b[?1049l") < text.rindex(b"q quit"):
    fail("tmdu drew after leaving the alternate screen", text)
try:
    restored = termios.tcgetattr(fd)[3]
except termios.error:
    restored = cooked  # the pty closed with the child; nothing left to check
if restored & termios.ICANON != cooked & termios.ICANON:
    fail("raw mode was not turned off")
print(f"explorer smoke test passed ({len(text)} bytes of output)")
