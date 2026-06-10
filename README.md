# ProtectMyEyes

C# WinForms 20-20-20 eye protection app for Visual Studio 2022.

## 功能

- 托盘常驻，每 20 分钟显示护眼屏。
- 锁屏时暂停护眼计时，解锁后重新计 20 分钟。
- 护眼屏显示倒计时和居中 Tips：`看看 20 英尺（约 6 米）外，放松眼睛。`
- 双击或 `Esc` 可关闭当前护眼屏。
- 定时护眼提前关闭会累计次数，并显示在右下角。
- `设置` 可修改背景图片/GIF、Tips、倒计时秒数、显示屏幕范围。
- 配置保存到 `%LOCALAPPDATA%\ProtectMyEyes\settings.json`。

## Build

Open `ProtectMyEyes.sln` in Visual Studio 2022 and build `ProtectMyEyes.App`.

Command line, on Windows with .NET 8 SDK:

```powershell
dotnet build .\ProtectMyEyes.sln
dotnet run --project .\tests\ProtectMyEyes.Tests\ProtectMyEyes.Tests.csproj
```

## Release

Small single-file builds. Requires .NET 8 Windows Desktop Runtime on the target machine.

```powershell
dotnet publish .\src\ProtectMyEyes.App\ProtectMyEyes.App.csproj -c Release -r win-x86 --self-contained false -p:PublishSingleFile=true -p:DebugType=None -p:DebugSymbols=false -o .\Release\win32
dotnet publish .\src\ProtectMyEyes.App\ProtectMyEyes.App.csproj -c Release -r win-x64 --self-contained false -p:PublishSingleFile=true -p:DebugType=None -p:DebugSymbols=false -o .\Release\win64
```
