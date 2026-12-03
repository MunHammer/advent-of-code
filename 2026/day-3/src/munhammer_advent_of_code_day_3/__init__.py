import sys


def main() -> None:
    grid: list[list[bool]] = []
    with open("input.txt") as file:
        for line in file:
            grid.append([])
            for c in line:
                if c == "\n":
                    break
                grid[-1].append(c == "#")
    if sys.argv[1] == "two":
        print(part_two(grid))
    else:
        print(part_one(grid))


def part_one(grid: list[list[bool]]) -> int:
    squares = 0
    for i in range(len(grid)):
        for j in range(len(grid[i])):
            for distance in range(1, len(grid[i]) - j):
                try:
                    if (
                        grid[i][j]
                        and grid[i][j + distance]
                        and grid[i + distance][j + distance]
                        and grid[i + distance][j]
                    ):
                        squares += 1
                except IndexError:
                    pass
    return squares


def part_two(grid: list[list[bool]]) -> int:
    squares = 0
    for i in range(len(grid)):
        for j in range(len(grid[i])):
            for distance in range(1, len(grid[i]) - j):
                for rotation in range(distance):
                    try:
                        if (
                            grid[i][j + rotation]
                            and grid[i + rotation][j + distance]
                            and grid[i + distance][j + distance - rotation]
                            and grid[i + distance - rotation][j]
                        ):
                            squares += 1
                    except IndexError:
                        pass
    return squares
