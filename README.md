# aoc-2026

Solving [Advent of Code 2026](https://adventofcode.com/) and learning Rust! I've detailed short notes for each problem.

## Day 1

As someone who has only read through a few chapters of *The Rust Programming Language*, this problem was a solid introduction to rust.

My solution reads the file's lines, creates a hashmap to count frequencies, and then inserts each tuple-pair hashmap entry into a `Vec`. Afterwards, I can sort and perform operations on this `Vec` (such as `.take(3)`, `.rev().take(3)`, and `.product()`) to easily retrieve and multiply the top 3 and bottom 3 elements for both parts. 
