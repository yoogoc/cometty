# Cometty GUI应用开发指南

## 第2阶段完成情况

### ✅ 已完成
- GUI应用框架设计完成
- AppModel和GuiApplication架构就位
- 事件循环框架搭建
- macOS特定的初始化代码准备

### 📋 第3阶段任务

#### 目标
将PTY（伪终端）和Shell通信集成到应用中

#### 主要任务
1. **portable-pty库集成**
   - 创建PTY管理器
   - 启动Shell进程
   - 建立I/O通信管道

2. **PTY处理器实现**
   - 读写PTY输出/输入
   - 处理Shell进程生命周期
   - 错误恢复

3. **应用集成**
   - 在GuiApplication中集成PTY
   - 连接事件循环与PTY I/O

#### 关键代码位置
- `src/terminal/pty.rs` - PTY管理器
- `src/app/gui.rs` - GUI应用主循环
- 任何新增的`src/app/*.rs`文件

---

## GPUI集成路线图（未来参考）

### GPUI是什么
- Zed编辑器使用的GPU加速UI框架
- 基于immediate-mode渲染
- 支持高性能、响应式UI

### GPUI正式集成步骤（可选）

如果想要完整的GPUI集成，需要：

1. **克隆Zed仓库**
   ```bash
   git clone https://github.com/zed-industries/zed.git
   cd zed
   ```

2. **设置工作区**
   - 在Cometty中配置Zed为本地路径依赖
   - 或者等待GPUI单独发布为crate

3. **GPUI应用框架**
   ```rust
   // 粗略示例（完整实现需要GPUI可用）
   use gpui::{App, Window, View, ViewContext};

   pub fn run_gpui_app(app_model: AppModel) -> Result<()> {
       App::new().run(|cx| {
           cx.new_window(|_| ComettyView::new(app_model))
       })
   }
   ```

4. **View实现**
   - 为Pane系统实现GPUI View
   - 为终端缓冲区实现渲染
   - 集成光标、颜色、文本渲染

### 当前策略
- Phase 1-2: 架构和框架搭建 ✓
- Phase 3-8: 核心功能（PTY、Pane、输入等）
- Phase 9+: 配置、AI、优化
- GPUI: 可在任何时间集成，架构支持替换

---

## 下一步行动

现在可以进入**第3阶段：PTY集成**
