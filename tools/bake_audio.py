"""Edit the five dry 48 kHz stereo masters into the embedded 24 kHz SFX bank.

Run with Python 3 and NumPy. Only the resulting assets/sound files are needed
for a game build. Masters are local production files, not distributed.
"""
import argparse
import wave
from pathlib import Path

import numpy as np

rate = 24000
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("masters", nargs="?", type=Path, default=Path("target/sound"))
parser.add_argument("--dest", type=Path, default=Path("assets/sound"))
args = parser.parse_args()
args.dest.mkdir(parents=True, exist_ok=True)


def read(name):
    with wave.open(str(args.masters / f"{name}.wav")) as wav:
        assert (wav.getnchannels(), wav.getframerate(), wav.getsampwidth()) == (2, rate * 2, 2)
        data = np.frombuffer(wav.readframes(wav.getnframes()), dtype="<i2")
    # Low-pass before decimation so that metal transients do not alias.
    k = np.sinc(np.arange(-40, 41) * 0.45) * np.hanning(81)
    return np.stack([np.convolve(c, k / k.sum(), "same")[::2] for c in data.reshape(-1, 2).T], axis=1)


def cut(src, name, t0, t1, loop=0, stereo=False):
    x = src[round(t0 * rate):round(t1 * rate)].copy()
    if not stereo:
        x = x.mean(axis=1, keepdims=True)
    x -= x.mean(axis=0)
    if loop:
        n = round(loop * rate)
        blend = np.linspace(0, np.pi / 2, n)[:, None]
        x[-n:] = x[-n:] * np.cos(blend) + x[:n] * np.sin(blend)
        x = x[n:]
    else:
        start = np.argmax(np.abs(x) > np.max(np.abs(x)) * 0.036)
        x = x[max(0, start - 180):]
        x[:40] *= np.linspace(0, 1, 40)[:, None]
        n = min(2700, len(x) // 4)
        x[-n:] *= np.linspace(1, 0, n)[:, None]
    x *= 31000 / np.max(np.abs(x))
    print(f"{name:12} {len(x)/rate:5.2f}s  {np.std(x)/32768:6.3f} RMS")
    x.round().astype("<i2").tofile(args.dest / f"{name}.pcm")


horn = read("horn")
for i, name in enumerate(("alarm", "rally", "loss")):
    cut(horn, name, i * 3, i * 3 + 2.85)
battle = read("battle")
for i, name in enumerate(("swing", "steel", "thump", "spark", "ice", "flame", "chime", "fall")):
    cut(battle, name, i * 2, i * 2 + 1.94)
foley = read("foley")
for i, t in enumerate((0.98, 1.57, 2.56, 3.82, 7.93, 8.27, 12.69, 13.58, 14.46)):
    cut(foley, f"step{i}", t - 0.074, t + 0.213)
brook = read("brook")
for i, t in enumerate((8.54, 8.90, 9.31, 10.29)):
    cut(brook, f"water{i}", t - 0.066, t + 0.248)
cut(brook, "brook", 0.1, 7.85, 0.78)
cut(read("vale"), "vale", 0, 21, 1.6, stereo=True)
