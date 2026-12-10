<div align="center">

# TokenLeft

**你的 AI 额度，一眼看清。**

把多个平台的余额、套餐额度和重置时间，收进一个安静的桌面小窗口。

![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8D8)
![Beta](https://img.shields.io/badge/状态-Beta-a193ce)

<img src="docs/images/tokenleft-dark.png" alt="TokenLeft 夜色主题：Codex 额度、DeepSeek 余额与低额度颜色提示" width="360" />

*真实应用截图 · 夜色主题。数值仅代表截图时的账户状态。*

</div>

## 少切几个网页，多专注一会儿

Codex 还剩多少？Kimi Code 的 5 小时额度什么时候重置？DeepSeek 余额还够吗？

TokenLeft 把分散的账户放进同一个面板，自动刷新，用颜色提示余量。需要时看一眼，不需要时贴边收起或隐藏到托盘。

## 功能亮点

- **多平台、多账户**：集中查看 API 余额、套餐额度和本机用量快照。
- **周期额度分开展示**：5 小时、每周等窗口使用紧凑进度条，搭配重置圆环倒计时；周期以平台返回为准。
- **像 QQ 一样靠边隐藏**：拖到左、右或上边缘，移出后收起，鼠标悬停展开，带滑动动画。
- **快捷键与托盘**：默认 `Ctrl + Alt + T` 显示／隐藏，可自定义快捷键，支持窗口置顶和开机启动。
- **五套主题与透明度**：雾紫、海蓝、青松、暖玫、夜色；背景不透明度可调，文字保持清晰。
- **颜色提示**：充足、偏低、接近耗尽分别显示不同颜色，百分比和余额阈值可独立设置。
- **后台刷新**：默认每 5 分钟更新，可手动刷新；失败后延长重试间隔，保留旧数据并标记过期或异常。

## 额度历史曲线

点击账户展开详情，可查看 24 小时、7 天、30 天或 60 天的额度曲线。成功查询后保存额度值、周期和来源时间，保留最近 60 天；历史位于应用数据目录的 history 文件夹，不保存 Key 或会话内容。关闭程序期间不会采样，断线不补点；Codex 按本地快照来源时间记录，不能视为持续实时查询。历史从启用功能后的成功采样开始。

## 支持的平台

这里的“平台”指余额或额度来源。同一平台的多个模型通常共享账户额度，不为每个模型重复计算余额。

| 平台 / 服务 | 接入方式 | 展示内容 |
| --- | --- | --- |
| **Codex** | 本机会话记录，无需 Key | 最近记录的周期额度、重置时间及最近会话累计 tokens；属于历史快照，不是实时账户查询 |
| **Kimi Code** | Kimi Code API Key，大陆／国际地区 | 接口返回的 5 小时、每周等套餐剩余与重置时间；无需本地 Server |
| **DeepSeek** | API Key | API 可用余额 |
| **OpenRouter** | Management Key | 账户剩余 Credits，USD；普通推理 Key 可能无权查询 |
| **硅基流动 SiliconFlow** | API Key，中国站接口适配 | API 余额；接口可能已停用，不保证可查询 |
| **阶跃星辰 StepFun** | API Key | API 余额，CNY |
| **Novita AI** | API Key | API 余额，转换为 USD |
| **智谱 GLM API** | API Key | API 账户余额，CNY，不包含 Coding Plan |
| **Z.ai API** | API Key | API 账户余额，USD，不包含 Coding Plan |
| **小米 MiMo API** | API Key | API 可用余额，保留原币种 |
| **其他服务** | 手动额度账户 | 自行填写剩余、总额、单位和重置时间；不自动扣减或重置 |

> 新增平台已实现适配器并通过解析测试，尚未逐一使用真实账户验证。能否查询取决于平台接口、地区和凭据权限。Claude、Gemini、GitHub Copilot 等订阅额度尚未接入。详见 [接入范围](PROVIDER-SUPPORT.md)。

API 钱包余额、订阅套餐额度、会话 tokens 分别展示，不用余额推算剩余 tokens。金额不做汇率换算；查询失败不会显示成零余额，重置时间到了也不会自行把额度改为 100%。

## 开始使用

1. 安装并启动 TokenLeft，点击 **添加账户**。
2. 选择平台，填写对应凭据。Codex 读取本机记录；Kimi Code 使用专用 Key，不是 Moonshot 开放平台 Key。
3. 点击 **刷新** 查看结果；点击账户名称展开数据来源和更多信息。
4. 在 **偏好设置** 中调整主题、透明度、刷新间隔、阈值和开机启动。

关闭窗口会隐藏到托盘，退出请使用托盘右键菜单。默认唤醒快捷键为 **`Ctrl + Alt + T`**。

**当前系统支持：Windows 10 / 11。** 基于跨平台框架 Tauri，macOS / Linux 尚未完成适配与验证。代码推送和 PR 会触发 GitHub Actions 自动测试、打包，也支持手动运行。前往 [Actions](https://github.com/wangzhongyu1997/tokenLeft/actions/workflows/build.yml)，打开成功的运行，在 Artifacts 下载 Windows 安装包（需登录 GitHub），解压后安装。产物保留 14 天；仅修改文档不会触发构建。推送 `v*` 版本标签会自动测试、打包并发布到 [Releases](https://github.com/wangzhongyu1997/tokenLeft/releases)，也可按下方步骤自行构建。

## 凭据与本地数据

- API Key 存入 **Windows 凭据管理器**，不写入项目配置或仓库。
- 设置、额度缓存保存在本机，无云同步；查询请求直接发往对应平台。
- Codex 从 `CODEX_HOME/sessions` 或 `%USERPROFILE%/.codex/sessions` 读取最近会话中的用量字段，不上传会话内容。
- 如本机文件加密策略限制读取会话记录，需要按所在环境规定取得授权。

## 本地开发

技术栈：**Tauri 2 · Rust · React · TypeScript · Vite**。

需要 Node.js、Rust stable（MSVC）、Visual Studio Build Tools 的“使用 C++ 的桌面开发”组件与 Windows SDK，以及 WebView2 Runtime。

```powershell
npm ci
npm run tauri dev
```

生成 Windows 安装包：

```powershell
npm run tauri build
```

输出目录：`src-tauri/target/release/bundle/nsis/`。

运行检查：

```powershell
npm run build
npm test
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

`develop.ps1` 是可选的本机辅助脚本，将 Cargo 缓存放在项目上一级目录。使用前请检查其中路径，一般开发直接使用上述命令即可。

## 致谢与反馈

多平台余额接入方式参考 [CC Switch](https://github.com/farion1231/cc-switch)。DeepSeek 图标来自官网，各品牌标识归相应权利人所有。本项目为独立工具，不代表相关平台官方。

欢迎在 [Issues](https://github.com/wangzhongyu1997/tokenLeft/issues) 提交问题或希望接入的平台。反馈查询问题时请提供平台、错误状态和脱敏后的响应结构，**不要上传 API Key、登录令牌或完整会话记录**。
## 自动发布版本

推送 `v*` 标签会触发 `.github/workflows/release.yml`：校验版本、运行前端和 Rust 测试、构建 Windows x64 安装包，最后发布 GitHub Release，附带安装包和 SHA-256 校验文件。不需要手动上传，也不需要额外配置个人 Token。

发布前同步 `package.json`、`package-lock.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml` 和 `src-tauri/Cargo.lock` 的版本，并提交。标签必须与应用版本一致，否则工作流会停止。

```powershell
# 当前应用版本为 0.1.0，首次发布可使用：
git tag v0.1.0
git push origin v0.1.0
```

`v0.2.0-beta.1` 这样的标签自动标为预发布（应用版本也应设为 `0.2.0-beta.1`）；`v0.2.0` 标为正式发布。构建失败不会发布，重复标签不覆盖已有 Release。安装包目前未配置代码签名。云端测试不能替代桌面交互实测。