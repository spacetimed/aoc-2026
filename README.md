# aoc-2026

Solving [Advent of Code 2026](https://adventofcode.com/) and learning Rust! I've detailed short notes for each problem.

## Day 1

After reading the first few chapters of *The Rust Programming Language*, this problem was a solid practical introduction to Rust.

My solution reads the file's lines, creates a hashmap to count frequencies, and then inserts each tuple-pair hashmap entry into a `Vec`. Afterwards, I can sort and perform operations on this `Vec` (such as `.take(3)`, `.rev().take(3)`, and `.product()`) to easily retrieve and multiply the top 3 and bottom 3 elements for both parts. 

## Day 2

For Day 2, I essentially only needed to use a `HashMap<char, i32>`, although rotating an array probably may have also been a simpler option.

For Part 1, each move to a color `c` represents a change in state, and only has to do the following:
```
total += d[c]             // jump to color c, add to total distance
d[i] = (d[i] - d[x]) % 6  // update distances to other colors 
d[c] = 6                  // update distance to this color
```

The second line was a bit unintuitive, but after sketching out the problem, I was able to spot that trick, and it made Part 2 quit easy. 

For Part 2, I made a "frequency counter" of all the available characters we can jump to. Then, I greedily selected the "best" character (furthest distance) relative to the current distance state, decremented its frequency, and updated the distance--exactly as in Part 1.