"""Read-only, allowlisted GPU timing summary. No raw log data is exported."""
import argparse
import json
import re
from pathlib import Path
from collections import defaultdict

from frame_report import timestamp

ANSI = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")
HEADER = re.compile(
    r"the card's time by what ran \(LARP_CARD_TIMES\), per frame over (\d+) frames: "
    r"graphics queue ([\d.]+) ms in \d+ kinds, compute queue ([\d.]+) ms in \d+ kinds, "
    r"([\d.]+) marks not taken"
)
ZONE = re.compile(r"(.+) ([\d.]+) \(([\d.]+), ([\d.]+)\)")
NAMES = {
    "layer: DLSS upscaling": "dlss",
    "layer: NIS sharpening of DLSS's picture": "nis",
    "layer: FSR frame generation": "fsr_fg",
    "layer: frame generation's copies of depth and motion vectors": "fg_inputs",
    "layer: frame generation's copy of the colour without the interface": "fg_hudless",
    "layer: frame generation's copies of the title's picture": "fg_picture",
    "layer: frame generation's pictures into the window": "fg_present",
    "between lists: a submission not yet sent": "unsent",
    "between lists: a submission sent and not begun": "queued",
}


def summarize(lines, start=None, end=None):
    samples = defaultdict(list)
    windows = 0
    frames_total = 0
    for raw in lines:
        line = ANSI.sub("", raw)
        head = HEADER.search(line)
        if not head:
            continue
        if start is not None or end is not None:
            instant = timestamp(line.split(maxsplit=1)[0])
            if (start is not None and instant < start) or (end is not None and instant >= end):
                continue
        frames = int(head[1])
        if frames <= 0:
            continue
        windows += 1
        frames_total += frames
        for key, value in zip(("graphics_queue", "compute_queue", "marks_not_taken"), head.groups()[1:]):
            samples[key].append((float(value), frames))
        _, sep, tail = line.partition("the heaviest as ms a frame (stretches a frame, the longest stretch in ms): ")
        if not sep:
            continue
        tail = tail.split("; the draws of all pipelines", 1)[0]
        per_window = {}
        for part in tail.split("; "):
            match = ZONE.fullmatch(part.strip())
            if not match:
                continue
            name = match[1]
            queue = "graphics"
            if name.endswith(" (compute queue)"):
                name = name[:-len(" (compute queue)")]
                queue = "compute"
            key = NAMES.get(name)
            if key is not None:
                per_window[key + "_" + queue] = float(match[2])
        for key, value in per_window.items():
            samples[key].append((value, frames))
    if not windows:
        return {"windows": 0, "frames": 0, "metrics": {}, "status": "no_card_times"}
    return {
        "windows": windows,
        "frames": frames_total,
        "status": "ok",
        "metrics": {
            key: {
                "weighted_mean": round(sum(v * n for v, n in values) / sum(n for _, n in values), 4),
                "windows_present": len(values),
                "frames_covered": sum(n for _, n in values),
                "coverage_percent": round(100 * sum(n for _, n in values) / frames_total, 1),
            }
            for key, values in sorted(samples.items())
        },
    }


def self_test():
    prefix = "the card's time by what ran (LARP_CARD_TIMES), per frame over "
    middle = " frames: graphics queue 10.00 ms in 4 kinds, compute queue 3.00 ms in 2 kinds, 0.0 marks not taken (list full); the heaviest as ms a frame (stretches a frame, the longest stretch in ms): "
    a = prefix + "100" + middle + "layer: DLSS upscaling 1.000 (1.0, 2.000); layer: FSR frame generation (compute queue) 2.000 (1.0, 3.000); C:\\private\\secret 4.000 (1.0, 5.000); the draws of all pipelines by their last stage's program"
    b = prefix + "300" + middle + "layer: DLSS upscaling 3.000 (1.0, 4.000)"
    out = summarize(["\x1b[32m" + a + "\x1b[0m", b])
    assert out["windows"] == 2 and out["frames"] == 400
    assert out["metrics"]["dlss_graphics"]["weighted_mean"] == 2.5
    assert out["metrics"]["fsr_fg_compute"]["coverage_percent"] == 25.0
    assert "secret" not in json.dumps(out)
    assert summarize(["no timing here"])["status"] == "no_card_times"
    timed = ["2026-01-01T10:00:00Z " + a, "2026-01-01T10:01:00Z " + b]
    selected = summarize(timed, timestamp("2026-01-01T11:00:30+01:00"), timestamp("2026-01-01T10:02:00Z"))
    assert selected["windows"] == 1 and selected["frames"] == 300
    assert selected["metrics"]["dlss_graphics"]["weighted_mean"] == 3.0
    assert "fsr_fg_compute" not in selected["metrics"]
    assert summarize(timed, end=timestamp("2026-01-01T10:00:00Z"))["windows"] == 0
    print("self-test: ok")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", nargs="?", type=Path)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--start", help="inclusive ISO timestamp with explicit UTC offset")
    parser.add_argument("--end", help="exclusive ISO timestamp with explicit UTC offset")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    if args.log is None:
        parser.error("log required")
    try:
        start = timestamp(args.start) if args.start else None
        end = timestamp(args.end) if args.end else None
        if start is not None and end is not None and start >= end:
            parser.error("start must be earlier than end")
        with args.log.open(encoding="utf-8-sig", errors="replace") as stream:
            result = summarize(stream, start, end)
    except OSError:
        parser.exit(2, "Could not read log.\n")
    except ValueError:
        parser.exit(2, "Invalid timestamp in arguments or log.\n")
    print(json.dumps(result, indent=2))
    return 0 if result["windows"] else 2


if __name__ == "__main__":
    raise SystemExit(main())
