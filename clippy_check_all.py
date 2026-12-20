#!/usr/bin/env python
import subprocess
import sys
import threading
import multiprocessing

features = [
    "api",
    "websockets",
    "frontend",
    "ntfy-notifications",
    "email-notifications",
    "dataminer-status",
    "minecraft-status",
    "website-status",
    "history",
    "auth",
]

def generate_combination(selected: list[str], current_feature: str, to_select: list[str]) -> list[list[str]]:
    if len(to_select) == 0:
        return [selected, selected + [current_feature]]
    return [
        *generate_combination(selected, to_select[0], to_select[1:]),
        *generate_combination(selected + [current_feature], to_select[0], to_select[1:]),
    ]
combinations = generate_combination([], features[0], features[1:])
results = [True for _ in range(len(combinations))]
_success = True

def run_clippy_check(*args) -> bool:
    global _success
    process = subprocess.run(
        ["cargo", "clippy", "--locked", "--color=always", *args, "--", "-D", "warnings"],
        encoding="utf-8",
        capture_output=True,
    )
    # if True:
    #     print(process.args)
    #     print(process.stdout, file=sys.stdout)
    #     print(process.stderr, file=sys.stderr)

    if process.returncode != 0:
        _success = False
        print(process.args)
        print(process.stdout, file=sys.stdout)
        print(process.stderr, file=sys.stderr)
        return False
    return True

def check_set(i: int) -> bool:
    feature_arg = ",".join(combinations[i])
    return run_clippy_check("--features", feature_arg)

def check_range(thread_idx: i, idx: range):
    for i in idx:
        if not check_set(i):
            results[thread_idx] = False
            return

if __name__ == '__main__':
    total = len(combinations)
    threads = []
    # THREAD_COUNT = 1
    THREAD_COUNT = multiprocessing.cpu_count()
    for i in range(THREAD_COUNT):
        range_start = int(total / THREAD_COUNT * i)
        range_end = int(total / THREAD_COUNT * (i + 1))
        # print(f"range: {range_start}..{range_end}")
        threads.append(threading.Thread(target=check_range, args=(i, range(range_start, range_end),)))
        threads[i].start()
    # for i in range(len(combinations)):
    #     threads.append(threading.Thread(target=check_set, args=(i,)))
    #     threads[i].start()
    for (i, thread) in enumerate(threads):
        thread.join()
        arg = ",".join(combinations[i])
        if results[i]:
            print(f"Thread {i} ({(i + 1) / THREAD_COUNT * 100:.2f}%) finished successfully.")
        else:
            print(f"\x1B[1;31mFAILED: Thread {i} ({(i + 1) / THREAD_COUNT * 100:.2f}%) failed.\x1B[0m")

    run_clippy_check("-p", "status-server-frontend-implementation", "--target", "wasm32-unknown-unknown")
    if not _success:
        print("Some tests failed.")
        sys.exit(1)
    else:
        print("All tests passed.")
    # subprocess.run(["cargo", "clippy", "--locked", "--color=always", "-p", "status-server-frontend-implementation", "--", "-D", "warnings"])

