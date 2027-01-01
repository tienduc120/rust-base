# Reviewing a change

The gates already check layers, lints, manifests, and tests. Review what they cannot see, in this order.

1. **Right change.** It does what was asked and nothing more. The tests fail without the code, and none repeats what another test proves. No gate got weaker, and the user has seen every new `#[expect]`. A decision a later change could contradict has an ADR.
2. **Layers.** A business rule in a handler or an adapter is in the wrong place. Time and ids arrive as values or through ports.
3. **Failure.** Every error keeps its cause and is translated once, at its boundary. Nothing internal reaches a client.
4. **Effects and concurrency.** An effect that cannot be rolled back sits outside the writes that must agree, and a retry does not repeat it. Every wait has a bound.
5. **Rust shape.** Ownership over `Rc`, `Arc`, or a `.clone()` that only quiets the borrow checker; an enum over an unclear bool; `Path` for paths; a secret redacted in its `Debug`; a named constant that says where its number comes from. A new `pub` item is justified.
6. **Evidence.** The author names what they ran and what they skipped.

Report whether it should merge, then the findings, worst first: file and line, what goes wrong, and the fix. Say what you did not read.
