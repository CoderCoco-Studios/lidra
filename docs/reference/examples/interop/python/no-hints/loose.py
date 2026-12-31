import sys
from typing import Iterator

def finish(sentence, end='.'):
    return sentence + end

def parts(count: int) -> Iterator[int]:
    for n in range(count):
        yield n

def twice(n):
    return n * 2

def say(text: str) -> str:
    print('from python', text)
    return text

def version() -> str:
    return sys.version.split()[0]
