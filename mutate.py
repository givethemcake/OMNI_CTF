#!/usr/bin/env python3
import sys


def toggle_case(ch: str) -> str | None:
    if ch.islower():
        return ch.upper()
    if ch.isupper():
        return ch.lower()
    return None


def mutate(word: str):
    if not word:
        return

    # Rule A: capitalize first character if it is a letter.
    if word[0].isalpha():
        word = word[0].upper() + word[1:]

    # Rule B: toggle one of the last three characters, if possible.
    start = max(0, len(word) - 3)

    for index in range(start, len(word)):
        toggled = toggle_case(word[index])

        if toggled is None:
            continue

        yield word[:index] + toggled + word[index + 1:]


def main() -> None:
    seen = set()

    with open(sys.argv[1], "r", encoding="latin-1", errors="ignore") as source:
        for line in source:
            word = line.rstrip("\r\n")

            for candidate in mutate(word):
                if candidate not in seen:
                    seen.add(candidate)
                    print(candidate)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(f"Usage: {sys.argv[0]} rockyou.txt")

    main()