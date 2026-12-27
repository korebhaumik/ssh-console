# Upstream license texts

Some crates name a license in `Cargo.toml` but publish without its text. These
are verbatim copies from the upstream repositories, used by
`scripts/third-party-notices.py` only for those crates.

- `accesskit-*`, `delegate-*`, `egui-*` and `russh-*` come from the release tag
  of the locked version; `profiling-*` from its published commit.
- `objc2-LICENSE-MIT-sheldon` comes from the objc2 0.5.3 commit and
  `objc2-LICENSE-MIT-marquart` from the later default branch, because the 0.6
  tags carry no MIT text. Both holders are credited for all objc2 crates.
- `dispatch` has no upstream license file. Its author and license metadata
  match the Sheldon text, which is reused.

When packaging reports a crate without a text, add the upstream file here and
map the crate in the script.
