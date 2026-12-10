<div align="center">
  <h1>Hoverglot</h1>
  <p>透明代理 LSP（Language Server Protocol）的悬浮提示提供多语言翻译功能。</p>
</div>


## 功能

- 悬浮提示多语言翻译
- 默认 Microsoft 翻译 / Google 翻译
- 自定义机器翻译接口 / LLM 大语言模型接口
- 延迟加载
- 失败回退


## 使用

下载

```shell
git clone https://github.com/p2mm2p/hoverglot.git
```

安装

```shell
cargo install --path ./hoverglot
```

配置

~/.config/hoverglot/config.toml

```toml
# 可选 Option
[translation]
provider = "openai"
api_key = "your-api-key"
target_language = "zh-CN"

[[backends]]
name = "rust"
extensions = [".rs"]
command = "rust-analyzer"
args = []

[[backends]]
name = "lua"
extensions = [".lua"]
command = "lua-language-server"
args = []
```


## 架构

```text
┌────────┐     ┌─────────────────────────┐     ┌───────────────┐
│ Editor │────►│  LSP 代理程序 hoverglot │────►│ rust-analyzer │
│(Client)│     │  (stdin/stdout)         │     │ (子进程)      │
│        │◄────│                         │◄────│               │
└────────┘     └─────────────────────────┘     └───────────────┘
```


## 许可

[MIT license](./LICENSE)
