# Android 盘面视觉回归

## 候选数字与边框间距

在 GitHub 上可直接对照下图。要切换场景、主题和宽度，请将 [candidate-edge-spacing](candidate-edge-spacing/) 整个目录下载到本地，用浏览器打开 [index.html](candidate-edge-spacing/index.html)。页面离线可用，点击盘面可查看原始 PNG。

| 调整前 [c2b4c7b](https://github.com/Serpens-HBC672/Sudoku-Research/commit/c2b4c7ba3e0d3d46ca887bc43050ec2ca480dda3) | 调整后 [ba49fd1](https://github.com/Serpens-HBC672/Sudoku-Research/commit/ba49fd1c1b8c2cb8ad9487f3f1adc968ebac424b) |
| --- | --- |
| ![浅色满候选盘面，调整前](candidate-edge-spacing/before/320-light-frames.png) | ![浅色满候选盘面，调整后](candidate-edge-spacing/after/320-light-frames.png) |
| ![深色区块摒除，调整前](candidate-edge-spacing/before/360-dark-lockedCandidate.png) | ![深色区块摒除，调整后](candidate-edge-spacing/after/360-dark-lockedCandidate.png) |

### 检查重点

- **边缘间距**　先看合成场景 `frames` 中的四角和上下两排。调整后，框线变细并向外移，外围八个数字略向格子中心移动，字号和 5 的位置保持不变。
- **高亮叠加**　用 `lockedCandidate`、`swordfish`、`selected` 和 `conflict` 检查行列、宫、选中和冲突状态。
- **分组与箭头**　用 `groupedAic`、`alsChain`、`deathBlossom` 和 `deathBlossom-focus` 检查圈线和箭头是否仍对准候选。合成场景 `gap-fixture` 中，两个候选 5 属于同一组，中间已填的 8 应保持清晰。

### 截图与验证

使用 Robolectric Native Graphics 在 Android API 34、xhdpi 下渲染 Compose 盘面。每版覆盖 10 个场景、浅色和深色两种主题，以及 320、360、600 dp 三种盘面宽度，共 60 对原图。两个目录以相同文件名配对，格式为 `宽度-主题-场景.png`。

调整后，360 dp 满候选盘面的像素回归测试 `GameScreenTest.framedCellsLeaveClearSpaceAroundAllEightOuterDigits` 通过，受测格子的四边可见留白，九个候选数字均有显示。截图未经过真机或模拟器验收。
