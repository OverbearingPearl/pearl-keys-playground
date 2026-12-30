<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme-header-dark.svg">
    <img src="docs/assets/readme-header-light.svg" alt="pearl-keys-playground：在真实终端里试 plain、vim、emacs 按键" width="640">
  </picture>
</p>

<p align="center">
  <a href="https://crates.io/crates/pearl-keys-playground"><img alt="crates.io" src="https://img.shields.io/crates/v/pearl-keys-playground?style=for-the-badge&logo=rust&labelColor=0B0B0C&color=0E9FD8"></a>
  <a href="https://github.com/OverbearingPearl/pearl-keys-playground/releases"><img alt="release" src="https://img.shields.io/github/v/release/OverbearingPearl/pearl-keys-playground?style=for-the-badge&label=release&labelColor=0B0B0C&color=FF8A2A"></a>
  <a href="https://github.com/OverbearingPearl/pearl-agent"><img alt="PEARL family" src="https://img.shields.io/badge/family-PEARL-3A78FF?style=for-the-badge&labelColor=0B0B0C"></a>
  <a href="docs/styles.md"><img alt="styles" src="https://img.shields.io/badge/docs-styles-FF8A2A?style=for-the-badge&labelColor=0B0B0C"></a>
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-3A78FF?style=for-the-badge&labelColor=0B0B0C"></a>
  <a href="Cargo.toml"><img alt="Rust 1.101+" src="https://img.shields.io/badge/rust-1.101%2B-D43DD0?style=for-the-badge&logo=rust&logoColor=white&labelColor=0B0B0C"></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>简体中文</b></p>

<p align="center"><sub>本文为译文；如与英文版 README 不一致，以英文版为准。</sub></p>

# pearl-keys-playground

在真实终端里试 `pearl-vim` 和 `pearl-emacs` 的按键，不用为了它们专门搭一个产品。

```sh
cargo install pearl-keys-playground
pearl-keys
```

`pearl-keys --version`（或 `-V`）只打印版本然后退出，不会打开终端；`pearl-keys --tier full|degraded|legacy` 可从一个模拟的支持档位启动。

## 它是什么

启动后默认是一个普通文本输入框。按 `F2` 会按 plain → vim → emacs → plain 循环切换风格；每次切换都清屏，把该风格自己的 ASCII 横幅写进草稿，并把光标放在横幅下那一行空行上。可以在 plain 里直接打字；在 vim 里按 `Esc`，用 `h/j/k/l` 移动；在 emacs 里试试 `C-f`、`C-k`、`C-y` 和 `C-s`。所有内容都不会写入磁盘。

`F1` 显示或隐藏当前风格的按键列表，`F3` 重置草稿，`F4` 循环模拟支持档位（实际 → full → degraded → legacy → 实际），`F5` 查看 legacy 档位启动时会显示的提示，`Ctrl-Q` 退出。草稿比框高时，用当前风格自己的翻页键滚动：plain 是 `PgUp`/`PgDn`，vim 是 `C-b`/`C-f`（还有 `C-u`/`C-d`、`C-y`/`C-e`、`zz`/`zt`/`zb`），emacs 是 `M-v`/`C-v`。翻页归宿主管，所以在这个 playground 的 emacs 里 `C-v` 是翻页，而 `C-y` 仍然是粘贴；编辑器 crate 本身仍把 `C-v` 当作粘贴。光标会跟着编辑走，在最后一行可见行按 `Enter` 能开出下一行并保持可见。emacs 的 `C-l` 会让光标所在行在框的中间、顶部和底部之间轮换；`C-u` 带数字会重复下一个编辑命令。

状态行显示当前风格、模式和翻页键；输入框下面的一行显示终端名称、键盘编码和支持档位，按键列表会标出降级终端会折叠的键。

| 按键 | 作用 |
|---|---|
| `F1` | 显示或隐藏当前风格的按键列表 |
| `F2` | 切换到下一种风格：plain → vim → emacs → plain，并清空草稿 |
| `F3` | 重置草稿和三个编辑器 |
| `F4` | 模拟下一个终端支持档位：实际 → full → degraded → legacy → 实际 |
| `F5` | 显示或隐藏 legacy 启动提示 |
| `Ctrl-Q` | 退出 |

## 为什么单独做一个 crate

编辑器是库：它们只决定按键的含义和 buffer 如何变化，终端交给驱动它们的人。这个 crate 就是宿主，负责给它们一块屏幕、一份共享草稿和六个自己的按键。把二进制塞进任一编辑器库，都会让所有使用该库的项目白白编译一套终端依赖。

## 在家族里的位置

- **基于：** [`pearl-text`](https://github.com/OverbearingPearl/pearl-text)、
  [`pearl-vim`](https://github.com/OverbearingPearl/pearl-vim)、
  [`pearl-emacs`](https://github.com/OverbearingPearl/pearl-emacs)、
  [`pearl-clipboard`](https://github.com/OverbearingPearl/pearl-clipboard)、
  [`pearl-terminal`](https://github.com/OverbearingPearl/pearl-terminal)、
  [`pearl-tui`](https://github.com/OverbearingPearl/pearl-tui)，以及用于故事测试的
  [`pearl-gwt`](https://github.com/OverbearingPearl/pearl-gwt)。
- **被谁使用：** 没有——它就是给人上手试用的那一端。

完整依赖关系见 [家族依赖图](https://github.com/OverbearingPearl/pearl-agent#the-family)。

## 文档

| 文档 | 内容 |
|------|------|
| [docs/styles.md](docs/styles.md) | 三个横幅、宿主按键、光标和状态栏 |
| [docs/terminals.md](docs/terminals.md) | 启动探测、键盘编码、不可用按键 |

## 构建与测试

```sh
make lint     # 家族共享的检查套件，位于 ci/
make test     # crates/*/tests/ 里的 gwt 故事
```

`ci/` 是 `ci-rust` 的子树；`config/ci.toml` 是本仓库自己的策略。

## 许可证

MIT
