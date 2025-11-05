中文 | [English](README.en.md)

## 简介
快速开发 Rust → WebAssembly 的最小模板：
- 仅依赖 Rust、wasm-bindgen 与简单脚本
- 默认生成 Web 与 Node 两套产物,可以轻易修改产物，只需要改变xtask/main.rs
- 自带 Vite + TS 最小示例
- 暂不支持 publish

## 环境
- Rust（stable）
- `wasm32-unknown-unknown` 目标
- `wasm-bindgen-cli`
- Node.js 与 pnpm

安装：
```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli
```

## 构建
```bash
cargo run -p xtask
# 或
pnpm build
```
产物输出：`pkg/web`（浏览器）与 `pkg/nodejs`（Node）。

## 运行示例（Vite）
```bash
cd examples/vite
pnpm i
pnpm dev
```
点击页面按钮触发从 Rust 导出的 `greet`（依赖浏览器 `alert`）。

## 结构
```
wasm/
├─ wasm_crate/   # Rust crate（导出 wasm）
├─ pkg/          # 构建产物（web、nodejs）
├─ xtask/        # 构建任务
├─ scripts/      # Node 包装脚本
└─ examples/     # Vite 示例
```

## 可扩展
> 但你可以轻松在 xtask 中加入：

    - 自动生成 package.json
    - 调用 wasm-opt, wasm-snip, minify
    - 一键 npm 发布
    - 文件校验 / CI hook

## License
ISC