# lwy-kits

Unified foundation monorepo mounted at `~/.learnwy/libs`.

- **DAG rule**: `standards (L0) < design (L1a) < {rust, web, apple} (L1b)`. Never add upward or sideways dependencies across subtrees.
- **No product coupling**: Keep all five subtrees product-agnostic and free of private/internal boundary details.
- **Gates**: Run `make check` (or `make gate-affected` for incremental changes) before pushing.
