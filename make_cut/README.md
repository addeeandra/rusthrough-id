# Build my own `cut` <small style="font-size: 0.8rem">with Rust</small>

Solved code challenges #4 by John Crickett on his Substack.
https://codingchallenges.substack.com/p/coding-challenge-4

What I learned from this code:

1. How to read arguments from CLI
2. Using `process::exit(...)` to handle panic gracefully with non-zero error code
3. How to read files and there's a small detail of `.lines()` in standard library
4. Use of `Box<dyn Error>` when we not yet knowing the type, in this case the Error (cons: it allocate a memory stack for it at runtime, cmiiw)
5. Pipe syntax such as `cut -d, -f"1 2" fourchords.csv | head -n5` signal a broken pipe and can be handled manually

<small style="font-size: 0.8rem">This is a learning project. This project NOT written with help of AI.<small>