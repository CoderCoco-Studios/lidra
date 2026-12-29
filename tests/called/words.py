"""Uses a package that brings a library along which runs functions it is given."""
import resource
import threading

import words


def again(word: str) -> bool:
    """Calls the library that waits for it."""
    return word != "a" and words.chosen(all=[word, "x"], keep=lambda other: other == "x") == ["x"]


def by(word: str) -> str:
    if word == "b":
        raise words.Unnamed(word="b")
    return word + "!"


def mine(word: str) -> bool:
    raise KeyError("mine")


print(words.chosen(all=["a", "bcd", "ef"], keep=again))
print(words.named(all=["a", "c"], by=by))
for run in [lambda: words.named(all=["a", "b"], by=by), lambda: words.chosen(all=["a"], keep=mine)]:
    try:
        print(run())
    except Exception as error:
        print(type(error).__name__, error)

wrong = []


def many() -> None:
    for _ in range(200):
        if words.chosen(all=["a", "bcd", "ef"], keep=again) != ["bcd", "ef"]:
            wrong.append("chosen")
        try:
            words.chosen(all=["a"], keep=mine)
            wrong.append("mine")
        except KeyError:
            pass
        try:
            words.named(all=["a", "b"], by=by)
            wrong.append("named")
        except words.Unnamed:
            pass


many()
many()
first = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
all_of_them = [threading.Thread(target=many) for _ in range(4)]
for one in all_of_them:
    one.start()
for one in all_of_them:
    one.join()
for _ in range(4):
    many()
print("wrong:", wrong, "more memory:", resource.getrusage(resource.RUSAGE_SELF).ru_maxrss > first + 16000)
