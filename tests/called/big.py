"""Uses a package whose library shares its big lists with Python."""
import os
import sys
import threading
import warnings

import big

COUNT = 20000
SUM = COUNT * (COUNT + 1) / 2 + COUNT / 2


def held() -> int:
    """How many big lists this program still has."""
    if sys.platform != "linux":
        return 0
    with open("/proc/self/maps") as maps:
        return sum("lidra-lists" in line for line in maps)


def spoils() -> None:
    try:
        big.spoiled(count=COUNT)
    except big.LidraBug as error:
        assert "It is too big." in str(error), error
    else:
        raise AssertionError("no bug")


def all_of_it() -> None:
    assert big.sum(count=COUNT) == SUM
    assert big.half(count=COUNT)[3] == 1.5
    spoils()


wrong = []


def many() -> None:
    try:
        for _ in range(10):
            all_of_it()
    except BaseException as error:
        wrong.append(error)


all_of_it()
assert held() == 0, held()
threads = [threading.Thread(target=many) for _ in range(4)]
for one in threads:
    one.start()
for one in threads:
    one.join()
assert not wrong, wrong
assert held() == 0, held()

# What Python keeps is as it was, though the call that gave it is over.
assert big.kept(count=COUNT) == 15003.0
all_of_it()
assert big.still() == 15003.0
big.gone()
all_of_it()
assert held() == 0, held()


# A copy of this program has lists of its own, also where it is made during a call.
def copies() -> int:
    global child
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        child = os.fork()
    if not child:
        many()
        os._exit(8 if wrong else 7)
    many()
    assert os.waitstatus_to_exitcode(os.waitpid(child, 0)[1]) == 7
    return 1


child = -1
sys.stdout.flush()
total = big.around(count=COUNT, by=copies)
assert not wrong, wrong
assert total == SUM, total
all_of_it()
assert held() == 0, held()
print("all is well")
