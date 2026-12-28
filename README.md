<p align="center"><img src="assets/ProtectMyEyes.png" width="88" alt="浅蓝双叶图标"></p>

# ProtectMyEyes · 护眼提醒

每工作 **20 分钟**，看向 **6 米外**，休息 **20 秒**。Windows 托盘工具，下载后双击运行。

**[下载 64 位](https://github.com/CooperLawGit/ProtectMyEyes/releases/latest/download/ProtectMyEyes-win64.exe)**　·　[下载 32 位](https://github.com/CooperLawGit/ProtectMyEyes/releases/latest/download/ProtectMyEyes-win32.exe)

## 使用

1. 大多数电脑选 64 位。启动后，在任务栏通知区域找到浅蓝色双叶图标。看不到时，展开隐藏图标。
2. **单击图标**打开设置，调整工作间隔、休息时长（5–3600 秒）、提示语和背景。保存后重新计时。
3. **右键 → 立即护眼**，随时休息一次。倒计时结束后自动关闭，也可双击护眼屏或按 `Esc` 提前结束。右键选择「退出」可停止提醒。

- **屏幕**　默认只显示在主屏。选择「所有屏幕」后，每块屏幕都显示倒计时，在任一屏幕双击即可全部关闭。
- **背景**　支持 JPG、PNG、BMP 和动态 GIF。清空图片后使用深蓝背景。
- **计时**　锁屏暂停，解锁后重新计时。提前结束定时休息会累计次数，完成一次定时休息后清零。手动休息不影响计数。

设置保存在 `%LOCALAPPDATA%\ProtectMyEyes\settings.json`。

<details>
<summary>从源码构建</summary>

安装 Rust stable（MSVC）、Visual Studio C++ 生成工具和 Windows SDK，在仓库根目录运行以下命令。

```powershell
cargo test --locked
cargo build --release --locked

rustup target add i686-pc-windows-msvc
cargo test --locked --target i686-pc-windows-msvc
cargo build --release --locked --target i686-pc-windows-msvc
```

64 位输出为 `target\release\ProtectMyEyes.exe`，32 位输出为 `target\i686-pc-windows-msvc\release\ProtectMyEyes.exe`。

[图标源文件](assets/ProtectMyEyes.svg) · [第三方许可](THIRD-PARTY-NOTICES.txt)

</details>
