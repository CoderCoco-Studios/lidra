from typing import Callable


class Box:
    made = 0

    def __init__(self, name: str, room: int = 3) -> None:
        self.name = name
        self.room = room
        self.things: list[str] = []
        Box.made += 1

    def __enter__(self) -> 'Box':
        return self

    def __exit__(self, *_: object) -> None:
        self.close()

    def close(self) -> None:
        print(f'closed {self.name}')

    def put(self, thing: str) -> int:
        self.things.append(thing)
        return len(self.things)

    @classmethod
    def total(cls) -> int:
        return cls.made

    @property
    def title(self) -> str:
        return self.name.title()

    def __len__(self) -> int:
        return len(self.things)

    def __getitem__(self, at: int) -> str:
        return self.things[at]

    def __str__(self) -> str:
        return f'Box {self.name} with {len(self.things)} things'


def each(words: list[str], change: Callable[[str], str]) -> list[str]:
    return [change(word) for word in words]
