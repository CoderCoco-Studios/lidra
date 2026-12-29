"""Uses a package that brings a library along which runs in a helper."""
import os
import resource
import sys
import threading
import warnings

import up


def by(n: int) -> int:
    """Calls the library that waits for it, through the same helper."""
    if n == 13:
        raise up.Unlucky(n=n)
    return up.more(n=n)


def mine(n: int) -> int:
    raise KeyError("mine")


def ends(run, how: type, said: str) -> None:
    try:
        run()
    except how as error:
        assert said in str(error), error
    else:
        raise AssertionError(said)


def all_of_it() -> None:
    assert up.all_of(all=[1, 5], by=by) == [2, 6]
    ends(lambda: up.all_of(all=[1, 13], by=by), up.Unlucky, "13 is unlucky.")
    ends(lambda: up.all_of(all=[1], by=mine), KeyError, "mine")
    ends(up.spoiled, up.LidraBug, "It is too big.")


all_of_it()

# A copy of this program starts a helper of its own.
sys.stdout.flush()
with warnings.catch_warnings():
    warnings.simplefilter("ignore")
    child = os.fork()
if not child:
    all_of_it()
    os._exit(7)
assert os.waitstatus_to_exitcode(os.waitpid(child, 0)[1]) == 7
all_of_it()

wrong = []


def many() -> None:
    try:
        for _ in range(100):
            all_of_it()
    except BaseException as error:
        wrong.append(error)


many()
many()
first = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
threads = [threading.Thread(target=many) for _ in range(4)]
for one in threads:
    one.start()
for one in threads:
    one.join()
many()
assert not wrong, wrong
more = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss - first
assert more < 16000, more
print("all is well")
