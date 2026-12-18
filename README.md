# IQBK 智慧积木（iqbk.com）

一个用 **Rust + Dioxus 0.7.10** 编写的跨平台示例项目，面向 **没看过 Dioxus 文档的 Rust 新手**。
代码里写了大量中文注释，目标是让你在“改一改、跑一跑”的过程中学会 Dioxus。

## 功能

- 首页：精选 15 本书 + 最新 18 篇文章，底部带“查看更多”入口
- 书籍列表：分类筛选 + 桌面/Web 分页（每页 18 本）；Android/iOS 移动端滚动到底自动追加
- 文章列表：分类筛选 + 桌面/Web 分页（每页 38 篇）；Android/iOS 移动端滚动到底自动追加
- 书籍详情：封面、简介、目录、同类推荐、评论区
- 章节阅读：正文阅读、上一章 / 下一章、侧边目录
- 文章详情：正文、文章信息、评论区
- 全站搜索：跨书籍和文章，独立搜索结果页
- 联系本站：联系方式与说明页面
- 登录、注册、个人中心和内容写入：页面暂作占位，等待认证 API
- 评论中心：全站评论流，可点回书籍 / 文章
- 评论当前只读；发表评论和发表文章暂未开放
- 响应式布局：电脑大屏、平板、手机小屏都能正常显示
- 一份代码，同时支持 **Web / 桌面（Windows、Linux）/ 安卓**

## 技术栈

| 库 | 作用 |
| --- | --- |
| dioxus 0.7.10 | UI 框架（组件、状态、事件） |
| dioxus-router 0.7.10 | 前端路由 |
| reqwest | 调用 Axum HTTP/JSON API |
| serde | 前后端 JSON 数据互转 |
| chrono | 时间戳格式化 |

> 书籍、章节、文章、分类、搜索和评论数据由独立的 Axum + SeaORM 后端从 PostgreSQL 读取。
> 后端项目与启动、迁移步骤见 [iqbk-frontend 后端说明](../iqbk-frontend/README.md)。

## 目录

```
iqbk-app/
├── Cargo.toml
├── build.rs
├── Dioxus.toml
├── .env.example
├── assets/main.css
├── docs/
│   ├── 01-项目树说明.md
│   ├── 02-如何新增一个页面.md
│   └── 03-调试与修改指南.md
└── src/ ...
```

- 每个文件/目录的作用：[docs/01-项目树说明.md](docs/01-项目树说明.md)
- 新增一个页面的完整步骤：[docs/02-如何新增一个页面.md](docs/02-如何新增一个页面.md)
- 从项目实战学习 Dioxus、调试和修改：[docs/03-调试与修改指南.md](docs/03-调试与修改指南.md)
- Axum 后端快速开始：[后端 README](../iqbk-frontend/README.md)
- 后端项目树与新手二次开发：[后端项目树教程](../iqbk-frontend/docs/01-后端项目树与二次开发.md)
- 后端线上部署与运维：[部署指南](../iqbk-frontend/docs/02-部署上线与运维.md)

**第一次学习 Dioxus，建议先运行 Web 版，再按 [实战教程](docs/03-调试与修改指南.md) 的阅读路线从 `main.rs` 跟到页面和状态。**

## 快速开始

### 1. 安装 Rust 与 Dioxus CLI

```bash
# 安装 Rust（已安装可跳过）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 安装 Dioxus CLI，版本必须与 Cargo.toml 中的 dioxus 一致
cargo install dioxus-cli --version 0.7.10 --locked
```

检查是否成功：

```bash
dx --version
```

### 2. 运行 Web 版

先按 [后端说明](../iqbk-frontend/README.md) 配置数据库并启动 API 服务，再启动前端：

```bash
cd iqbk-app
dx serve --platform web
```

前端默认连接 `http://127.0.0.1:3000`。如 API 地址不同，在启动前端时设置编译期环境变量：

```bash
cp .env.example .env
# 编辑 .env，将 URL 改成 Axum API 的地址
dx serve --platform web
```

`.env` 中设置：

```dotenv
IQBK_API_BASE_URL=http://127.0.0.1:3000
```

前端的 `build.rs` 会在编译时读取项目根目录的 `.env`，将 API 地址编入程序；`.env` 已被 Git 忽略。修改地址后重新运行 `dx serve` 或重新打包。也可以用操作系统环境变量 `IQBK_API_BASE_URL` 覆盖 `.env`，适合 CI/CD 和部署构建。前端 `.env` 只放 API 地址，不要放数据库连接串或密码。

浏览器打开终端里提示的地址（默认 http://localhost:8080）。API 未启动、数据库不可用或 CORS 未配置时，前端会明确显示连接错误，不会回退到演示数据。
用浏览器开发者工具切换到手机尺寸，可以看到响应式布局的效果。

### 3. 运行桌面版

```bash
dx serve --platform desktop
```

桌面版也会调用 `IQBK_API_BASE_URL` 指定的 API。Android 模拟器里 `127.0.0.1` 默认指向模拟器本身，而不是开发机。推荐用 ADB 反向端口转发，这样前端仍可使用 `.env` 中的 `http://127.0.0.1:3000`，后端也能继续只监听本机回环地址：

```bash
# 先列出已有模拟器名称：
$ANDROID_HOME/emulator/emulator -list-avds
# 如果列出了名称，例如 Pixel_8_API_35，就在一个终端启动它：
$ANDROID_HOME/emulator/emulator -avd Pixel_8_API_35
# 模拟器已启动且 adb devices 能看到设备后执行
adb reverse --list
adb reverse tcp:3000 tcp:3000

# 在模拟器浏览器打开，应显示 {"status":"ok"}
# http://127.0.0.1:3000/api/health

# 另一个终端启动/安装并运行移动端
cd iqbk-app
dx serve --platform android
```

模拟器重启或 ADB 连接断开后，再执行一次 `adb reverse tcp:3000 tcp:3000`。真机通过 USB 调试时也可尝试 `adb reverse`；若通过局域网访问，需要 API 监听 `0.0.0.0:3000`、配置防火墙及 Android 明文流量策略。当前 Android 开发包允许回环地址的 HTTP，但直接使用 `http://10.0.2.2:3000` 等非回环地址可能还会被 Android 明文流量策略拦截。生产环境请使用 HTTPS。

**Linux（Ubuntu / Linux Mint）需要先安装系统依赖：**

```bash
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev \
  libjavascriptcoregtk-4.1-dev libxdo-dev build-essential pkg-config
```

> 说明：`libxdo-dev` 是 Dioxus 桌面端“全局热键”功能的依赖，缺少它链接时会报
> `unable to find library -lxdo`。本机 Linux Mint 22.3 已实测通过。

**Windows** 需要：

- 安装 [Microsoft Visual Studio C++ 生成工具](https://visualstudio.microsoft.com/visual-cpp-build-tools/)（勾选“使用 C++ 的桌面开发”）；
- Windows 10/11 一般已自带 WebView2；如果没有，安装 [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。

### 4. 运行安卓版

```bash
# 安装安卓编译目标
rustup target add aarch64-linux-android armv7-linux-androideabi

# 需要提前准备：JDK 17、Android SDK、Android NDK。
# 本开发环境已把变量写入 ~/.bashrc；新终端会自动加载。
# 当前已打开的终端如需立即生效，可执行：source ~/.bashrc

# 编译出 APK（不需要模拟器）
dx build --platform android

# 连接模拟器或真机后直接安装运行
dx serve --platform android
```

**本机已实测**（Linux Mint 22.3）：

- JDK：`sudo apt install openjdk-17-jdk-headless`
- SDK/NDK：用 `cmdline-tools` 的 `sdkmanager` 安装 `platform-tools`、`platforms;android-34`、
  `build-tools;34.0.0`、`ndk;26.1.10909125`、`emulator`、系统镜像；
- 生成的 APK 在 `target/dx/iqbk-app/debug/android/app/app/build/outputs/apk/debug/app-debug.apk`；
- **国内网络注意**：Gradle 官方源 `services.gradle.org` 可能超时。如果卡在下载 Gradle，
  可以手动从腾讯镜像下载后放进 wrapper 缓存：
  `~/.gradle/wrapper/dists/gradle-9.1.0-bin/<hash>/` 下放入 `gradle-9.1.0-bin.zip`、
  解压并新建空文件 `gradle-9.1.0-bin.zip.ok`，wrapper 就会跳过下载。

首次运行会自动创建 Android 工程并启动模拟器/真机。
具体环境变量因操作系统而异，遇到问题可以先运行 `dx doctor` 查看环境检查结果。

### 5. 打包发布

```bash
dx bundle --release --platform web      # 生成静态网站
dx bundle --release --platform desktop  # 生成桌面安装包

dx bundle --release --platform android  # 生成 APK（新终端自动加载 Android 环境变量）
```

产物在 `target/dx/` 目录下。

### 6. 部署 Web 版到 Linux 服务器

Web 版是静态站点，不需要在服务器上安装 Rust 或运行应用进程。以下以 Linux + Nginx 为例；如果使用宝塔、云托管或对象存储静态网站，只要把构建产物作为网站根目录，并配置 SPA 路由回退即可。

#### 6.1 构建发布文件

在本地项目根目录执行。正式环境要在编译时将 API 地址设为可从用户设备访问的 HTTPS 地址：

```bash
IQBK_API_BASE_URL=https://api.example.com dx bundle --release --platform web
```

`IQBK_API_BASE_URL` 也可以写入前端 `.env` 后再执行打包命令；发布产物会包含构建时的 API 地址。Web/桌面开发机一般使用 `http://127.0.0.1:3000`；Android 模拟器调试可配合上方 `adb reverse` 使用同一个回环地址。真机长期使用应配置 HTTPS API 域名。

构建完成后，待部署文件位于：

```text
target/dx/iqbk-app/release/web/public/
```

将 `public/` 目录中的**所有内容**一起部署，保留其中的 `index.html`、JavaScript、WASM 和资源文件结构。不要只上传 `index.html`。

#### 6.2 上传到服务器

先在服务器创建站点目录（下面以 `/var/www/iqbk-app` 为例）：

```bash
sudo mkdir -p /var/www/iqbk-app
sudo chown "$USER":"$USER" /var/www/iqbk-app
```

在本地项目根目录将构建结果上传到服务器。把 `user` 和 `server-ip` 换成实际的 SSH 用户名和服务器地址：

```bash
rsync -avz --delete target/dx/iqbk-app/release/web/public/ \
  user@server-ip:/var/www/iqbk-app/
```

`--delete` 会清除服务器目录中已不属于本次构建的旧文件，因此目标路径应专用于这个站点。

#### 6.3 配置 Nginx

在服务器创建站点配置，例如 `/etc/nginx/sites-available/iqbk-app`。将 `example.com` 替换为已解析到本服务器的域名；如果暂时没有域名，可先使用服务器 IP 测试：

```nginx
server {
  listen 80;
  server_name example.com www.example.com;
  root /var/www/iqbk-app;
  index index.html;

  location / {
    try_files $uri $uri/ /index.html;
  }

  location ~* \.(js|wasm|css|png|jpg|jpeg|gif|svg|ico|woff2?)$ {
    try_files $uri =404;
    expires 7d;
    add_header Cache-Control "public";
  }
}
```

启用站点并重载 Nginx（不同发行版的配置目录可能不同）：

```bash
sudo ln -s /etc/nginx/sites-available/iqbk-app /etc/nginx/sites-enabled/iqbk-app
sudo nginx -t
sudo systemctl reload nginx
```

请为正式网站配置 HTTPS，并确保防火墙放行 80/443 端口。上线后直接打开首页，再刷新一个详情页（例如 `/books/1`）；详情页刷新后仍能正常显示，说明 Nginx 的 `try_files ... /index.html` 路由回退已生效。

前端是静态站点，Axum API 需要单独部署并配置 HTTPS。请让后端 CORS 允许前端站点来源，或在反向代理中将 API 同源转发；不要把数据库连接串放进前端环境变量。

## 你应该从哪里开始读代码？

1. `src/main.rs`：程序入口，只有几行；
2. `src/app.rs`：根组件、API 初始化、全局状态和 CSS；
3. `src/route.rs`：路由表，看 URL 怎么对应页面；
4. `src/pages/home.rs`：最典型的页面，包含列表渲染与 Signal；
5. `src/api.rs`：前端 HTTP/JSON 请求；
6. `src/components/comment_section.rs`：只读评论列表和条件渲染；
7. `src/data/mod.rs`：API 响应缓存与前端登录状态。

## 说明

- 登录、注册、评论写入和文章发布接口暂未开放，前端对应页面为说明占位。
- 未配置封面图时使用 CSS 渐变占位，不依赖外部图片。
- 项目保留了数据库表的完整字段，方便对照 SQL 学习；界面只使用其中一部分。
