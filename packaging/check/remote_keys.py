"""Hold a remote-desktop connection to wayvnc, so that the desktop has a mouse and a
keyboard, and press a key for each line read: `F11` or `Return`.

`mash 45` holds and lets go of the arrow keys for 45 seconds, at moments that keep changing."""

import random
import socket
import struct
import sys
import time

KEYS = {"F11": 0xFFC8, "Return": 0xFF0D}
ARROWS = [0xFF51, 0xFF52, 0xFF53, 0xFF54]

link = socket.create_connection(("127.0.0.1", 5900), timeout=20)


def read(count):
    data = b""
    while len(data) < count:
        part = link.recv(count - len(data))
        if not part:
            sys.exit("the connection closed")
        data += part
    return data


read(12)
link.sendall(b"RFB 003.008\n")
offered = read(read(1)[0])
if 1 not in offered:
    sys.exit(f"no open security type in {offered!r}")
link.sendall(b"\x01")
if read(4) != b"\0\0\0\0":
    sys.exit("refused")
link.sendall(b"\x01")
width, height = struct.unpack(">HH", read(4))
read(16)
read(struct.unpack(">I", read(4))[0])
link.sendall(struct.pack(">BBHH", 5, 0, width // 2, height // 2))
print("connected", flush=True)


def press(code, held, rest):
    for down, wait in ((1, held), (0, rest)):
        link.sendall(struct.pack(">BBxxI", 4, down, code))
        time.sleep(wait)


def mash(seconds):
    chance = random.Random(1)
    end = time.monotonic() + seconds
    presses = 0
    while time.monotonic() < end:
        # Long enough to repeat: desktop.sh makes a held key start repeating after 0.1 s.
        press(chance.choice(ARROWS), chance.uniform(0.12, 0.25), chance.uniform(0.01, 0.05))
        presses += 1
    print(f"mashed {presses}", flush=True)


for line in sys.stdin:
    command, *amount = line.split()
    if command == "mash":
        mash(float(amount[0]))
    else:
        press(KEYS[command], 0.2, 0.2)
