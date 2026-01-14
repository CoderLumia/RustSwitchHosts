# RustSwitchHosts

[English](#english) | [简体中文](#简体中文)

---

## English

**RustSwitchHosts** is a modern hosts file management tool built with **Rust**, **Tauri**, and **React**. This project is inspired by and references the original [SwitchHosts](https://github.com/oldj/SwitchHosts) project by [oldj](https://github.com/oldj), which is built with Electron.

### About

RustSwitchHosts is a Rust-based rewrite of the popular SwitchHosts application, offering improved performance, smaller bundle size, and better system integration through Tauri's native approach.

### Features

- ✅ **Hosts File Management**: Read and write system hosts file
- ✅ **Scheme Management**: Create, edit, delete, and view hosts schemes
- ✅ **Quick Switching**: Enable/disable schemes with a single click
- ✅ **Change History**: View full backup of hosts file when schemes are toggled
- ✅ **On-demand Permissions**: Request elevated privileges only when needed
- ✅ **Cross-platform**: macOS, Linux, and Windows support
- ✅ **Modern UI**: Built with React and Tailwind CSS
- ✅ **Data Persistence**: JSON-based storage for schemes and history

### Screenshot

*Screenshot coming soon*

### Technology Stack

**Backend:**
- Rust
- Tauri 2.x
- Serde (Serialization)
- Chrono (Date/Time)
- UUID (Unique Identifiers)

**Frontend:**
- React 18
- TypeScript
- Vite
- Tailwind CSS
- Zustand (State Management)

### Installation

#### Prerequisites

- Rust 1.70+
- Node.js 18+
- pnpm or npm

#### Development

```bash
# Clone the repository
git clone <repository-url>
cd rust-switch-hosts

# Install dependencies
cd frontend
pnpm install
cd ..

# Run in development mode
cargo tauri dev
```

#### Build

```bash
# Build the application
cargo tauri build
```

The built application will be in `src-tauri/target/release/bundle/` directory.

For detailed build instructions, see [Build Guide](./docs/guides/BUILD_GUIDE.md).

### Data Storage

Application data is stored in:
- **macOS/Linux**: `~/.SwitchHosts/data.json`
- **Windows**: `%USERPROFILE%\.SwitchHosts\data.json`

History records are stored in:
- **macOS/Linux**: `~/.SwitchHosts/history.json`
- **Windows**: `%USERPROFILE%\.SwitchHosts\history.json`

### Permissions

Modifying the hosts file requires administrator/root privileges. The application will request permissions on-demand when you toggle a scheme.

### Project Structure

```
rust-switch-hosts/
├── src/                    # Rust backend code
│   ├── config/             # Configuration management
│   ├── hosts/              # Hosts file operations
│   ├── storage/            # Data storage (schemes, history)
│   ├── system/            # System interactions (permissions, platform)
│   └── utils/              # Utility functions
├── src-tauri/              # Tauri configuration
│   ├── src/main.rs        # Tauri commands
│   └── icons/              # Application icons
├── frontend/                # Frontend code
│   ├── src/
│   │   ├── api/           # API wrappers
│   │   ├── components/     # React components
│   │   ├── store/         # State management
│   │   └── types/         # TypeScript types
│   └── package.json
└── docs/                    # Documentation
```

### Documentation

Comprehensive documentation is available in the [`docs/`](./docs/) directory:

- 📐 [Design Documents](./docs/design/) - Feature design and implementation plans
- 💻 [Development Docs](./docs/development/) - Code reviews, project status, TODOs
- 🔧 [Fix Records](./docs/fixes/) - Detailed fix records
- 🧪 [Testing Docs](./docs/testing/) - Testing guides
- 📖 [User Guides](./docs/guides/) - Startup and usage guides

See [docs/README.md](./docs/README.md) for the full documentation index.

### Known Limitations

- No syntax highlighting (planned)
- No remote configuration sync (planned)
- No system tray support (planned)
- No automatic backup (planned)

### Roadmap

- [ ] Syntax highlighting for hosts entries
- [ ] Remote hosts configuration sync
- [ ] System tray integration
- [ ] Settings interface
- [ ] Logging system
- [ ] Import/export functionality

### Credits

This project is inspired by and references the original [SwitchHosts](https://github.com/oldj/SwitchHosts) project by [oldj](https://github.com/oldj), which is licensed under the Apache License 2.0.

**Original SwitchHosts:**
- Repository: https://github.com/oldj/SwitchHosts
- Homepage: https://switchhosts.vercel.app
- License: Apache-2.0

### License

This project is licensed under the MIT License - see the [LICENSE](./LICENSE) file for details.

### Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

---

## 简体中文

**RustSwitchHosts** 是一个基于 **Rust**、**Tauri** 和 **React** 构建的现代化 hosts 文件管理工具。本项目参考并受 [oldj](https://github.com/oldj) 开发的原始 [SwitchHosts](https://github.com/oldj/SwitchHosts) 项目启发，该项目基于 Electron 构建。

### 关于

RustSwitchHosts 是流行的 SwitchHosts 应用的 Rust 重写版本，通过 Tauri 的原生方式提供更好的性能、更小的打包体积和更好的系统集成。

### 功能特性

- ✅ **Hosts 文件管理**：读取和写入系统 hosts 文件
- ✅ **方案管理**：创建、编辑、删除和查看 hosts 方案
- ✅ **快速切换**：一键启用/停用方案
- ✅ **变更历史**：查看方案切换时的 hosts 文件全量备份
- ✅ **按需权限**：仅在需要时请求管理员权限
- ✅ **跨平台支持**：macOS、Linux 和 Windows
- ✅ **现代化 UI**：基于 React 和 Tailwind CSS 构建
- ✅ **数据持久化**：基于 JSON 的方案和历史记录存储

### 截图

*截图即将添加*

### 技术栈

**后端：**
- Rust
- Tauri 2.x
- Serde（序列化）
- Chrono（日期时间）
- UUID（唯一标识符）

**前端：**
- React 18
- TypeScript
- Vite
- Tailwind CSS
- Zustand（状态管理）

### 安装

#### 前置要求

- Rust 1.70+
- Node.js 18+
- pnpm 或 npm

#### 开发模式

```bash
# 克隆仓库
git clone <repository-url>
cd rust-switch-hosts

# 安装依赖
cd frontend
pnpm install
cd ..

# 启动开发模式
cargo tauri dev
```

#### 构建

```bash
# 构建应用
cargo tauri build
```

构建产物位于 `src-tauri/target/release/bundle/` 目录。

详细构建说明请查看 [构建指南](./docs/guides/BUILD_GUIDE.md)。

### 数据存储

应用数据存储在：
- **macOS/Linux**: `~/.SwitchHosts/data.json`
- **Windows**: `%USERPROFILE%\.SwitchHosts\data.json`

历史记录存储在：
- **macOS/Linux**: `~/.SwitchHosts/history.json`
- **Windows**: `%USERPROFILE%\.SwitchHosts\history.json`

### 权限说明

修改 hosts 文件需要管理员/root 权限。应用会在切换方案时按需请求权限。

### 项目结构

```
rust-switch-hosts/
├── src/                    # Rust 后端代码
│   ├── config/             # 配置管理
│   ├── hosts/              # Hosts 文件操作
│   ├── storage/            # 数据存储（方案、历史）
│   ├── system/             # 系统交互（权限、平台）
│   └── utils/              # 工具函数
├── src-tauri/              # Tauri 配置
│   ├── src/main.rs        # Tauri 命令
│   └── icons/              # 应用图标
├── frontend/                # 前端代码
│   ├── src/
│   │   ├── api/           # API 封装
│   │   ├── components/     # React 组件
│   │   ├── store/         # 状态管理
│   │   └── types/         # TypeScript 类型
│   └── package.json
└── docs/                    # 文档
```

### 文档

完整文档位于 [`docs/`](./docs/) 目录：

- 📐 [设计文档](./docs/design/) - 功能设计和实现规划
- 💻 [开发文档](./docs/development/) - 代码审查、项目状态、待办事项
- 🔧 [问题修复记录](./docs/fixes/) - 详细的问题修复记录
- 🧪 [测试文档](./docs/testing/) - 测试指南
- 📖 [使用指南](./docs/guides/) - 启动和使用指南

详细文档索引请查看 [docs/README.md](./docs/README.md)。

### 使用说明

#### 首次运行

1. 启动应用（无需管理员权限）
2. 创建第一个 Hosts 方案
3. 切换方案时会自动请求权限

#### 创建方案

1. 点击"新建方案"按钮
2. 输入方案名称
3. 输入 hosts 内容（例如：`127.0.0.1 localhost`）
4. 方案会自动保存

#### 切换方案

1. 在方案列表中找到要启用的方案
2. 点击切换开关
3. 系统会请求管理员权限
4. 方案内容会自动添加到系统 hosts 文件

#### 查看历史

1. 点击"变更历史"标签页
2. 查看所有方案切换的历史记录
3. 点击记录查看详细的 hosts 文件备份内容
4. 可以复制历史记录中的内容

### 已知限制

- 不支持语法高亮（计划中）
- 不支持远程配置同步（计划中）
- 不支持系统托盘（计划中）
- 不支持自动备份（计划中）

### 后续计划

- [ ] 添加语法高亮
- [ ] 实现远程配置同步
- [ ] 添加系统托盘支持
- [ ] 实现设置界面
- [ ] 添加日志系统
- [ ] 导入/导出功能

### 致谢

本项目参考并受 [oldj](https://github.com/oldj) 开发的原始 [SwitchHosts](https://github.com/oldj/SwitchHosts) 项目启发，该项目采用 Apache License 2.0 许可证。

**原始 SwitchHosts 项目：**
- 仓库：https://github.com/oldj/SwitchHosts
- 主页：https://switchhosts.vercel.app
- 许可证：Apache-2.0

### 许可证

本项目采用 MIT 许可证 - 详见 [LICENSE](./LICENSE) 文件。

### 贡献

欢迎贡献代码！请随时提交 Pull Request。

---

## 与原项目的区别

| 特性 | 原版 SwitchHosts | RustSwitchHosts |
|------|-----------------|------------------|
| 技术栈 | Electron + React | Tauri + Rust + React |
| 打包体积 | 较大 | 更小 |
| 性能 | 良好 | 更优 |
| 内存占用 | 较高 | 更低 |
| 系统集成 | 一般 | 更好 |
| 权限管理 | 启动时请求 | 按需请求 |
| 变更历史 | 支持 | 支持（简化版） |
| 远程配置 | 支持 | 计划中 |
| 语法高亮 | 支持 | 计划中 |

## 开发

### 添加新的 Tauri Command

1. 在 `src-tauri/src/main.rs` 中定义 command 函数
2. 使用 `#[tauri::command]` 宏标记
3. 在 `main()` 函数的 `invoke_handler` 中注册

### 添加新的前端组件

1. 在 `frontend/src/components/` 中创建组件文件
2. 在 `frontend/src/App.tsx` 中导入和使用

### 修改状态管理

编辑 `frontend/src/store/schemesStore.ts` 文件。

---

**注意**：本项目是参考原版 SwitchHosts 实现的 Rust 版本，旨在提供更好的性能和更小的打包体积。原版 SwitchHosts 是一个优秀的项目，本项目向其致敬。
