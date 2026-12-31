# Ice

**Liquid while you build it. Frozen when you share it.**

Ice is a memory-safe systems language where data is changeable while it has one owner and shareable once frozen. It has no garbage collector, no lifetime parameters and no data races in safe code.

> [!IMPORTANT]
> **Ice is a design, not a working language yet.** The grammar is tested and the plan is complete. The compiler has not been written.

```ice
use std.system.System

struct Index { words: Map[Str, Int] }

fn build(text: Str) -> Index {
    var words = Map[Str, Int].new()
    for word in text.split(' ') {
        words.at_or_default(take word.clone()) += 1
    }
    Index(words: take words)
}

fn main(mut sys: System) ! Error {
    let text = sys.files.read_text("book.txt")?
    let index: ice Index = freeze build(text)   // now nobody can change it

    tasks group {
        for word in ["frost", "melt"] {
            let shared = index.share()          // same data, no copy, no lock
            let key = word.clone()
            group.spawn(take || look_up(shared, key))
        }
    }
}
```

## Why

- **One idea instead of many.** Data has one owner who can change it, or it is frozen and anyone can read it. That removes data races and gives the optimiser facts it normally has to guess.
- **Memory layout is a choice of type.** Swap `List[T]` for `Columns[T]` and the same loop runs over packed columns. In our [layout measurement](docs/evidence.md#raw-numbers-for-e9), layout alone changed a best-case loop by 6x to 60x.
- **Checks stay on.** Overflow and bounds errors stop the program in every build.
- **Rebuilds are part of the design.** Every function body can be checked alone and in parallel.

Speed goals against Rust, C, Go, Izel and Blood are [written as targets](docs/MASTER.md#targets) and will be reported as measured, including losses.

## Documents

| | |
|---|---|
| [Master document](docs/MASTER.md) | The whole project in one file |
| [Checklist](CHECKLIST.md) | Every step to 1.0, and the final test after it |
| [Capabilities](docs/capabilities.md) | What each language family is best at, and Ice's answer |
| [Agent guide](AGENTS.md), [task cards](docs/tasks/README.md), [no guessing](docs/implementation/no-guessing.md) | How an AI agent works through the checklist |
| [Exact reference](docs/implementation/reference.md), [standard library](docs/spec/std.md) | Formats, layouts, error codes, limits, names |
| [Language](docs/spec/language.md), [memory model](docs/spec/memory.md), [grammar](docs/spec/grammar.lark) | The specification |
| [Compiler](docs/implementation/compiler.md), [quality](docs/implementation/quality.md), [acceptance](docs/implementation/acceptance.md) | How it is built, tested and accepted |
| [Decisions](docs/decisions.md), [evidence](docs/evidence.md) | Why, with sources |

## Try what exists

```sh
cargo run -- version
python tools/check_all.py
```

## Licence

[MIT](LICENSE)
