# TokenLeft

Windows AI 用量桌面面板，使用 Tauri 2、Rust、React 和 TypeScript。

## 开发

需要 Node.js、Rust stable，以及 Visual Studio Build Tools 的 C++ 桌面开发组件与 Windows SDK。

```powershell
npm install
npm run tauri dev
```

```powershell
npm run build
npm test
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build
```

## 数据来源

- Codex：读取 `CODEX_HOME/sessions` 或 `%USERPROFILE%/.codex/sessions` 最近 32 个会话文件末尾的额度记录。展示来源时间，不代表实时账户状态；不会推测重置后的额度。累计 tokens 仅代表选中会话。
- DeepSeek：官方 `https://api.deepseek.com/user/balance`，需要 API Key。
- Kimi Code: Direct GET /coding/v1/usages using a Kimi Code API Key. Select mainland China (api.kimi.com) or global (api.kimi.ai). No local server required. Existing accounts must re-enter their API Key. Endpoint access and reported quotas depend on the provider.
- 其他平台：通过手动额度账户记录，明确标识手动数据，不自动扣减或重置。

凭据通过 Windows 凭据管理器保存。设置保存在应用配置目录，额度快照在 WebView 本地缓存。无云端同步。

## 操作

拖动标题栏移动面板，靠近屏幕左、右、上边缘后，鼠标移出约 650ms 收起。鼠标移至边条展开。设置或编辑账户时暂停收起。

默认 `Ctrl+Alt+T` 显示/隐藏；托盘左键唤醒，右键退出。关闭按钮隐藏到托盘。开机启动在设置中开启，启动后隐藏运行。

默认每 5 分钟刷新，失败后指数退避至最多 1 小时。查询失败保留旧数据并提示，历史快照超过两倍刷新间隔（至少 10 分钟）显示过期。余额按原币种比较阈值，不做汇率换算。

## 接口参考

- [DeepSeek 官方余额文档](https://api-docs.deepseek.com/zh-cn/api/get-user-balance/)
- [Kimi Server API](https://www.kimi.com/code/docs/en/kimi-code-cli/reference/server-api.html)
- [Codex App Server](https://developers.openai.com/codex/app-server)

桌面功能需在 Windows 原生构建中验证，浏览器预览仅支持界面与手动额度。
