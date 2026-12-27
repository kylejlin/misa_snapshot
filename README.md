# Misa (snapshot)

Misa is a minimalist dependently typed language.
I built it during my undergraduate studies to better understand the Calculus of Inductive Constructions.

This is a snapshot of a personal learning project.
It is not intended for production use.
I have not established soundness or other metatheoretic properties of its type system.

See [this example](./src/examples/wellFoundedDivision.octo) for an implementation of natural-number division using well-founded recursion.

## Building

Misa is a Rust library.
There is no executable.
You can build and test with `cargo test`.

## Implementation Choices

- De Bruijn indices for variable binding
- Content-addressed interning
- Memoized type checking and normalization

## Inspiration

- Christine Paulin-Mohring, [Introduction to the Calculus of Inductive Constructions](https://hal.inria.fr/hal-01094195)
- Benjamin C. Pierce et al., [Logical Foundations](https://softwarefoundations.cis.upenn.edu/lf-current/index.html)
- Benjamin C. Pierce, [Types and Programming Languages](https://mitpress.mit.edu/9780262162098/types-and-programming-languages/)
