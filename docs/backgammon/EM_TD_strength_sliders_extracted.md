# EM / TD 强度滑条：源代码提取

来源文件：`Backgammon(Single File Ver) - Built by Claude.html`

本摘录保留原始代码内容与原始行号范围。两个 Web Component 的 CSS、内部 HTML 模板和交互 JavaScript 都完整保留；末尾另摘出档位映射、算法注册和设置面板接线代码。它是源代码摘录，不是脱离原项目即可独立运行的完整程序。

## 统计口径

- TD / GNUBG 滑条组件：原文件第 64–870 行，共 807 行。
- EM / Expectiminimax 滑条组件：原文件第 873–1546 行，共 674 行。
- 两个完整组件合计：1,481 行。
- 组件内部 CSS：TD 229 行（112–340），EM 141 行（914–1054），合计 **370 行**；这里按物理行统计，包含注释与空行，不含 `<style>` 标签。
- 组件内 JavaScript：TD 542 行、EM 503 行，合计 1,045 行。
- Shadow DOM HTML 模板：TD 33 行、EM 27 行，合计 60 行。
- 另外摘录 28 行算法档位映射、注册和设置面板接线代码。组件主体与补充逻辑合计 **1,509 行原始代码**（不含本说明和章节标题）；下面两个组件代码块还保留了 4 行原文件 `<script>` 边界标签，因此代码块实际合计 1,513 行。

---

## 1. TD / GNUBG：`gpt-effort-slider`

原文件第 63–871 行（包含 `<script>` 标签）；组件主体为第 64–870 行。

```html
<script>
/* <gpt-effort-slider> — ChatGPT 风格的档位滑条（磁吸 + 弹簧 + 粒子流 + 最高档彩纸）
 * 改编自 zanwei/chatgpt-model-selector（MIT License, Copyright (c) 2026 Zanwei Guo）：
 * 保留原作的滑条/轨道/刻度/填充/滑块/粒子/彩纸的样式与动画，去掉了触发按钮和弹出菜单，
 * 改为直接内嵌在设置面板里；档位数由 min/max 决定，value 为实际数值（如 1~5）。
 * 事件：拖动或键盘改变档位时触发 input 与 change，event.target.value 即当前数值。
 * 第二版：去掉白色卡片，配色改为跟随页面主题变量（--ac / --fg / --sub / --ln），默认是暖棕底配金色。
 * 第三版：最高档加强——流动的炽橙→珊瑚→玫红渐变、更密更快更亮的粒子、滑块光晕呼吸、更大的彩纸迸发。 */
class GptEffortSlider extends HTMLElement {
  static observedAttributes = ['value'];

  #tiers = [];
  #min = 1;
  #max = 5;
  #index = 0;          // 已确定的档位序号（0 ~ last）
  #dragPos = null;     // 拖动中的连续位置 0–1，否则为 null
  #dragging = false;
  #activePointer = null;
  #dragGeom = null;
  #hoveringSlider = false;
  #bound = false;
  #visible = false;
  #particles = [];
  #raf = 0;
  #sparkLast = 0;
  #sparkBox = null;
  #energy = 0;         // 0 → 1：最高档时粒子的“兴奋度”，平滑过渡
  #baseCount = 6;
  #confettiParts = [];
  #confettiRaf = 0;
  #confettiLast = 0;
  #confettiBox = null;
  #lastBurst = 0;
  #burstFiredThisGesture = false;
  #snapSettleCb = null;
  #resizeObserver = null;
  #intersectionObserver = null;
  #snapTimer = 0;
  #reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  #onMotionPrefChange = () => {
    if (this.#visible) this.#startSparkles();
    if (this.#reducedMotion.matches) this.#stopConfetti();
  };

  constructor() {
    super();
    this.attachShadow({ mode: 'open' });
    this.shadowRoot.innerHTML = `
    <style>
      :host {
        /* 配色跟随页面主题变量（--ac / --fg / --sub / --ln），页面没有时用这里的暖棕默认值 */
        --accent: var(--ac, #e2b25a);
        --accent-deep: #c98a2e;
        --accent-light: #f3cf7a;
        --accent-pale: #ffe6a3;
        --ultra-text: #ffa05a;
        --ink: var(--fg, #f0e6d2);
        --ink-2: var(--sub, #bfae92);
        --ink-3: #7a6446;
        --track: #3a2e22;
        --track-edge: var(--ln, #4a3a28);
        --knob: #fff8ea;
        --ease-out: cubic-bezier(0.32, 0.72, 0, 1);
        --ease-swap: cubic-bezier(0.2, 0, 0, 1);
        /* gently overdamped spring: single ~4% overshoot, no secondary oscillation */
        --spring: linear(0, 0.062 3.4%, 0.24 7.5%, 0.51 12.5%, 0.76 17.9%, 0.905 22.4%,
          0.997 27.2%, 1.038 32.4%, 1.05 37.4%, 1.044 42.7%, 1.028 49.2%,
          1.012 56.9%, 1.003 65.7%, 0.999 76%, 1);
        display: flow-root;
        position: relative;
        margin: 6px 0 2px;
        font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", "PingFang SC", "Noto Sans SC", system-ui, sans-serif;
        -webkit-font-smoothing: antialiased;
        font-variant-numeric: tabular-nums;
        user-select: none;
        -webkit-user-select: none;
      }
      * { box-sizing: border-box; }
      svg { display: block; }
      .visually-hidden {
        position: absolute;
        width: 1px; height: 1px;
        overflow: hidden;
        clip-path: inset(50%);
        white-space: nowrap;
      }

      /* 去掉了原作的白色卡片。这一层只是看不见的裁剪区：四周比滑条各宽一圈用来框住彩纸，
         用负外边距抵消，不影响布局；不拦截点击（只有滑条本身接收指针）。 */
      .card {
        margin: -18px -16px;
        padding: 18px 16px;
        overflow: hidden;
        pointer-events: none;
      }
      .slider { pointer-events: auto; }
      .adv-header {
        position: relative;
        height: 22px;
        margin-bottom: 13px;
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 10px;
        font-size: 14px;
        white-space: nowrap;
      }
      /* 左侧常驻：“推理努力程度：” 固定不动，只有后面的档位名在切换时做模糊淡入 */
      .hdr-left { flex: none; display: flex; align-items: center; }
      .cap { color: var(--ink-2); }
      .cap:empty { display: none; }
      .tier {
        font-weight: 600;
        letter-spacing: -0.01em;
        color: var(--ink);
        display: inline-block;
        transition: color 220ms var(--ease-out);
      }
      .tier.is-ultra { color: var(--ultra-text); }
      /* 右侧：三层文字互相模糊淡入淡出（常态 / 悬停拖动 / 最高档） */
      .hdr-right { position: relative; flex: 1; align-self: stretch; min-width: 0; }
      .hdr-layer {
        position: absolute;
        inset: 0;
        display: flex;
        align-items: center;
        opacity: 0;
        translate: 0 3px;
        filter: blur(3px);
        pointer-events: none;
        transition: opacity 200ms var(--ease-swap), translate 200ms var(--ease-swap), filter 200ms var(--ease-swap);
      }
      .hdr-layer.is-active {
        opacity: 1;
        translate: 0 0;
        filter: blur(0);
      }
      .hdr-rest, .hdr-labels, .hdr-warning { justify-content: flex-end; }
      .hdr-rest .bolt-badge { color: var(--accent); margin-right: 1px; }
      .hdr-labels span { font-size: 14px; color: var(--ink-2); }
      .hdr-warning span {
        font-size: 14px;
        font-weight: 600;
        letter-spacing: -0.01em;
        background: linear-gradient(90deg, #ff9a3c, #ff5f6a);
        -webkit-background-clip: text;
        background-clip: text;
        color: transparent;
      }

      /* ---- slider ---- */
      .slider {
        position: relative;
        height: 38px;
        touch-action: none;
        cursor: grab;
        outline: none;
      }
      .slider.is-dragging { cursor: grabbing; }
      .slider:focus-visible::after {
        content: "";
        position: absolute;
        inset: -4px;
        border-radius: 999px;
        border: 2px solid var(--accent);
        pointer-events: none;
      }
      .track {
        position: absolute;
        left: 0; right: 0;
        top: 50%;
        translate: 0 -50%;
        height: 28px;
        border-radius: 999px;
        background: var(--track);
        box-shadow: inset 0 0 0 1px var(--track-edge);
        overflow: hidden;
      }
      .ticks {
        position: absolute;
        inset: 0;
        pointer-events: none;
      }
      .tick {
        position: absolute;
        top: 50%;
        width: 5px;
        height: 5px;
        border-radius: 999px;
        background: var(--ink-3);
        translate: -50% -50%;
      }
      .fill {
        position: absolute;
        left: 0; top: 0; bottom: 0;
        border-radius: 999px;
        background: var(--accent);
        overflow: hidden;
        width: 50%;
      }
      .fill::after {
        /* 最高档渐变层，叠在纯色之上淡入 */
        content: "";
        position: absolute;
        inset: 0;
        /* 一个周期：深橙 → 亮橙 → 珊瑚 → 玫红 → 再回来；渐变宽度是容器的两倍，平移半个宽度刚好首尾相接 */
        background: linear-gradient(90deg,
          #e8801a 0%, #ffa030 8.33%, #ff6a45 16.67%, #f0457a 25%, #ff6a45 33.33%, #ffa030 41.67%,
          #e8801a 50%, #ffa030 58.33%, #ff6a45 66.67%, #f0457a 75%, #ff6a45 83.33%, #ffa030 91.67%, #e8801a 100%);
        background-size: 200% 100%;
        opacity: 0;
        transition: opacity 300ms var(--ease-out);
      }
      .slider.is-ultra .fill::after { opacity: 1; animation: ultra-flow 2.6s linear infinite; }
      @keyframes ultra-flow { from { background-position: 0 0; } to { background-position: 100% 0; } }
      .sparkles {
        position: absolute;
        inset: 0;
        width: 100%;
        height: 100%;
        z-index: 1;
      }
      /* 到达最高档时的彩纸迸发——覆盖在滑条上，不拦截输入 */
      .confetti {
        position: absolute;
        left: -32px;
        top: -40px;
        pointer-events: none;
        z-index: 3;
      }
      .knob {
        position: absolute;
        top: 50%;
        width: 34px;
        height: 34px;
        border-radius: 999px;
        background: var(--knob);
        translate: -50% -50%;
        left: 50%;
        box-shadow:
          0 0 0 0.5px rgba(0, 0, 0, 0.25),
          0 1px 2px rgba(0, 0, 0, 0.35),
          0 2px 6px rgba(0, 0, 0, 0.40);
        transition: scale 140ms var(--ease-out);
      }
      /* 拖动时更深的阴影放在伪元素上用透明度渐变，避免每帧重绘 box-shadow */
      .knob::after {
        content: "";
        position: absolute;
        inset: 0;
        border-radius: 999px;
        box-shadow:
          0 2px 3px rgba(0, 0, 0, 0.30),
          0 4px 10px rgba(0, 0, 0, 0.40);
        opacity: 0;
        transition: opacity 140ms var(--ease-out);
      }
      .knob::before {
        content: "";
        position: absolute;
        inset: -3px;
        border-radius: 999px;
        box-shadow: 0 0 0 2px rgba(255, 150, 70, 0.38), 0 0 14px 2px rgba(255, 110, 70, 0.55);
        opacity: 0;
        transition: opacity 300ms var(--ease-out);
        pointer-events: none;
      }
      .slider.is-ultra .knob::before { opacity: 1; animation: ultra-halo 1.6s ease-in-out infinite alternate; }
      @keyframes ultra-halo { from { opacity: 0.45; scale: 0.98; } to { opacity: 1; scale: 1.07; } }
      .slider.is-snapping .fill { transition: width 380ms var(--spring); }
      .slider.is-snapping .knob { transition: left 380ms var(--spring), scale 140ms var(--ease-out); }
      .slider.is-dragging .knob { scale: 1.04; }
      .slider.is-dragging .knob::after { opacity: 1; }

      @media (prefers-reduced-motion: reduce) {
        *, *::before, *::after { transition-duration: 0.01ms !important; }
        .fill::after, .knob::before { animation: none !important; }
      }
    </style>

    <div class="card">
      <div class="adv-header">
        <div class="hdr-left"><span class="cap"></span><span class="tier"></span></div>
        <div class="hdr-right">
          <div class="hdr-layer hdr-rest is-active">
            <svg class="bolt-badge" width="15" height="15" viewBox="0 0 20 20" fill="currentColor" aria-hidden="true">
              <path d="M11.983 1.907a.75.75 0 0 0-1.292-.657l-8.5 9.5A.75.75 0 0 0 2.75 12h6.572l-1.305 6.093a.75.75 0 0 0 1.292.657l8.5-9.5A.75.75 0 0 0 17.25 8h-6.572l1.305-6.093Z"/>
            </svg>
          </div>
          <div class="hdr-layer hdr-labels">
            <span>更快 ↔ 更强</span>
          </div>
          <div class="hdr-layer hdr-warning">
            <span>每步计算更久</span>
          </div>
        </div>
      </div>

      <div class="slider" role="slider" tabindex="0"
           aria-orientation="horizontal"
           aria-describedby="slider-desc">
        <span class="visually-hidden" id="slider-desc">向左更快，向右更强。可拖动，也可用方向键调整。</span>
        <div class="track">
          <div class="ticks"></div>
          <div class="fill">
            <canvas class="sparkles" aria-hidden="true"></canvas>
          </div>
        </div>
        <div class="knob"></div>
        <canvas class="confetti" aria-hidden="true"></canvas>
      </div>
    </div>
    `;
  }

  /* ======================= lifecycle ======================= */

  connectedCallback() {
    const $ = (s) => this.shadowRoot.querySelector(s);
    this.$tier = $('.tier');
    this.$cap = $('.cap');
    this.$hdrRest = $('.hdr-rest');
    this.$hdrLabels = $('.hdr-labels');
    this.$hdrWarning = $('.hdr-warning');
    this.$slider = $('.slider');
    this.$track = $('.track');
    this.$ticks = $('.ticks');
    this.$fill = $('.fill');
    this.$knob = $('.knob');
    this.$canvas = $('.sparkles');
    this.$confetti = $('.confetti');

    const num = (n, d) => { const v = parseInt(this.getAttribute(n), 10); return Number.isFinite(v) ? v : d; };
    this.#min = num('min', 1);
    this.#max = Math.max(this.#min + 1, num('max', 5));
    this.#index = this.#clampIndex(num('value', this.#min) - this.#min);
    this.$slider.setAttribute('aria-label', this.getAttribute('label') || '算法强度');
    const cap = this.getAttribute('caption');
    this.$cap.textContent = cap ? cap + '：' : '';
    this.$slider.setAttribute('aria-valuemin', String(this.#min));
    this.$slider.setAttribute('aria-valuemax', String(this.#max));

    if (!this.#bound) {
      this.#bound = true;
      this.#buildTicks();
      this.#bind();
    }
    this.#reducedMotion.addEventListener?.('change', this.#onMotionPrefChange);
    this.#renderState({ animateTier: false });

    this.#resizeObserver = new ResizeObserver(() => {
      this.#layoutSlider();
      this.#sizeCanvas();
      if (this.#dragging) {
        this.#dragGeom = { rect: this.$track.getBoundingClientRect(), ...this.#metrics() };
      }
      if (this.#visible) this.#startSparkles(); // 尺寸变化后重绘（减少动效时为静态帧）
    });
    this.#resizeObserver.observe(this.$track);

    // 不在屏幕上（含切到别的标签页）时停掉粒子循环，省电
    this.#intersectionObserver = new IntersectionObserver((entries) => {
      const vis = entries[entries.length - 1].isIntersecting;
      if (vis === this.#visible) return;
      this.#visible = vis;
      if (vis) { this.#layoutSlider(); this.#sizeCanvas(); this.#startSparkles(); }
      else { cancelAnimationFrame(this.#raf); this.#raf = 0; this.#stopConfetti(); }
    });
    this.#intersectionObserver.observe(this);
  }

  disconnectedCallback() {
    this.#resizeObserver?.disconnect();
    this.#resizeObserver = null;
    this.#intersectionObserver?.disconnect();
    this.#intersectionObserver = null;
    this.#reducedMotion.removeEventListener?.('change', this.#onMotionPrefChange);
    cancelAnimationFrame(this.#raf);
    this.#raf = 0;
    this.#stopConfetti();
    this.#snapSettleCb = null;
    clearTimeout(this.#snapTimer);
    this.#visible = false;
    this.#dragging = false;
    this.#activePointer = null;
    this.#dragGeom = null;
    this.#dragPos = null;
    this.#hoveringSlider = false;
    this.$slider?.classList.remove('is-dragging', 'is-snapping');
  }

  attributeChangedCallback(name, _old, val) {
    if (!this.$slider) return;
    if (name === 'value') {
      const i = this.#clampIndex(parseInt(val, 10) - this.#min);
      if (i !== this.#index) {
        this.#index = i;
        const last = this.#last;
        // 等滑块落位后再放彩纸，而不是还在弹簧过程中
        this.#snapSettleCb = i === last ? () => { if (this.#index === last) this.#fireConfetti(); } : null;
        this.#renderState({ snap: true });
        if (i === last && this.#reducedMotion.matches) this.#snapSettleCb = null;
      }
    }
  }

  get value() { return this.#min + this.#index; }
  set value(v) { this.setAttribute('value', String(this.#min + this.#clampIndex(v - this.#min))); }
  get tiers() { return this.#tiers; }
  set tiers(arr) {
    this.#tiers = Array.isArray(arr) ? arr.slice() : [];
    if (this.$slider) this.#renderState({ position: false, animateTier: false });
  }

  get #last() { return this.#max - this.#min; }
  #clampIndex(v) { return Math.min(this.#last, Math.max(0, Number.isFinite(v) ? Math.round(v) : 0)); }
  #tierName() { return this.#tiers[this.#index] ?? String(this.#min + this.#index); }

  /* ======================= events ======================= */

  #bind() {
    // 悬停滑条 → 顶部文字淡入“更快 / 更强”
    this.$slider.addEventListener('pointerenter', () => { this.#hoveringSlider = true; this.#syncHeader(); });
    this.$slider.addEventListener('pointerleave', () => { this.#hoveringSlider = false; this.#syncHeader(); });

    // 拖动 / 点击（只响应一个指针，忽略多余触点）
    this.$slider.addEventListener('pointerdown', (e) => {
      if (this.#activePointer !== null) return;
      this.#activePointer = e.pointerId;
      e.preventDefault();
      this.$slider.focus({ preventScroll: true });
      try { this.$slider.setPointerCapture(e.pointerId); } catch {}
      this.#dragging = true;
      this.#burstFiredThisGesture = false;
      // 每次手势只量一次几何，拖动中不再读布局
      this.#dragGeom = { rect: this.$track.getBoundingClientRect(), ...this.#metrics() };
      this.$slider.classList.add('is-dragging');
      this.#stopSnap();
      this.#dragTo(e);
    });
    this.$slider.addEventListener('pointermove', (e) => {
      if (this.#dragging && e.pointerId === this.#activePointer) this.#dragTo(e);
    });
    const release = (e) => {
      if (!this.#dragging || e.pointerId !== this.#activePointer) return;
      const last = this.#last;
      this.#dragging = false;
      this.#activePointer = null;
      this.#dragGeom = null;
      this.$slider.classList.remove('is-dragging');
      const pos = this.#dragPos ?? this.#index / last;
      this.#dragPos = null;
      const target = Math.round(pos * last);
      // 先落位后庆祝：松手后滑块停到最高档时才放，每次手势只放一次
      const celebrate = target === last && !this.#burstFiredThisGesture;
      if (celebrate) this.#burstFiredThisGesture = true;
      // 恰好松在刻度上 → 没有过渡动画，立即庆祝
      const farFromStop = Math.abs(pos * last - target) * (this.#metrics().span / last) > 2;
      if (celebrate && farFromStop) {
        this.#snapSettleCb = () => { if (this.#index === last) this.#fireConfetti(); };
      }
      this.#commit(target, { snap: true });
      if (celebrate && !farFromStop) this.#fireConfetti();
    };
    this.$slider.addEventListener('pointerup', release);
    this.$slider.addEventListener('pointercancel', release);

    // 键盘：方向键 / Home / End，立即生效、无动画
    this.$slider.addEventListener('keydown', (e) => {
      const step = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[e.key];
      if (step !== undefined) {
        e.preventDefault();
        this.#commit(this.#index + step, { snap: false });
      } else if (e.key === 'Home') { e.preventDefault(); this.#commit(0, { snap: false }); }
      else if (e.key === 'End')   { e.preventDefault(); this.#commit(this.#last, { snap: false }); }
    });
  }

  /* ======================= slider ======================= */

  #buildTicks() {
    this.$ticks.textContent = '';
    for (let i = 0; i <= this.#last; i++) {
      const dot = document.createElement('div');
      dot.className = 'tick';
      this.$ticks.appendChild(dot);
    }
  }

  #metrics() {
    const w = this.$track.clientWidth;
    const K = 34;                 // 滑块直径
    const min = K / 2;
    const max = w - K / 2;
    return { w, K, min, max, span: max - min };
  }

  #layoutSlider() {
    const { min, span } = this.#metrics();
    if (span <= 0) return;
    const last = this.#last;
    const dots = this.$ticks.children;
    for (let i = 0; i < dots.length; i++) {
      dots[i].style.left = (min + (i / last) * span) + 'px';
    }
    this.#positionKnob(this.#dragPos ?? this.#index / last);
  }

  #positionKnob(pos) {
    const { min, span, K } = this.#metrics();
    if (span <= 0) return;
    const cx = min + pos * span;
    this.$knob.style.left = cx + 'px';
    this.$fill.style.width = (cx + K / 2) + 'px';
  }

  // 打断进行中的弹簧动画而不让滑块“瞬移”：先冻结在当前动画位置，再去掉过渡类
  #stopSnap() {
    if (this.$slider.classList.contains('is-snapping')) {
      this.$knob.style.left = getComputedStyle(this.$knob).left;
      this.$fill.style.width = getComputedStyle(this.$fill).width;
      this.$slider.classList.remove('is-snapping');
    }
    this.#snapSettleCb = null;
    clearTimeout(this.#snapTimer);
  }

  #dragTo(e) {
    if (this.$slider.classList.contains('is-snapping')) this.#stopSnap();
    const { rect, w, K } = this.#dragGeom ?? { rect: this.$track.getBoundingClientRect(), ...this.#metrics() };
    if (!rect.width || w <= K) return;
    // 沿轨道的比例与缩放无关
    const frac = (e.clientX - rect.left) / rect.width;
    const pos = Math.min(1, Math.max(0, (frac * w - K / 2) / (w - K)));
    this.#dragPos = pos;
    this.#positionKnob(pos);
    // 实时预览：拖动时由最近的刻度驱动文字与主题
    const nearest = Math.round(pos * this.#last);
    if (nearest !== this.#index) {
      this.#index = nearest;
      this.#renderState({ position: false });
      this.#emit();
    }
  }

  #beginSnap() {
    const settle = this.#snapSettleCb;
    this.#snapSettleCb = null;
    if (this.#reducedMotion.matches) return;
    if (this.#dragging) return; // 手指按着时绝不加动画
    this.$slider.classList.add('is-snapping');
    const clear = () => {
      this.$slider.classList.remove('is-snapping');
      this.$knob.removeEventListener('transitionend', onEnd);
      clearTimeout(this.#snapTimer);
      settle?.();
    };
    const onEnd = (e) => { if (e.propertyName === 'left') clear(); };
    this.$knob.addEventListener('transitionend', onEnd);
    clearTimeout(this.#snapTimer);
    this.#snapTimer = setTimeout(clear, 460); // transitionend 没触发时的兜底
  }

  #commit(i, { snap }) {
    i = this.#clampIndex(i);
    const changed = i !== this.#index;
    this.#index = i;
    if (snap) this.#beginSnap();
    this.#renderState();
    if (changed) this.#emit();
    if (changed && i === this.#last && !snap) this.#fireConfetti(); // 键盘路径：滑块已在刻度上
  }

  #renderState({ position = true, animateTier = true, snap = false } = {}) {
    const isUltra = this.#index === this.#last;
    const name = this.#tierName();

    if (position) {
      if (snap) this.#beginSnap();
      this.#positionKnob(this.#index / this.#last);
    }
    this.$slider.classList.toggle('is-ultra', isUltra);
    this.$slider.setAttribute('aria-valuenow', String(this.#min + this.#index));
    this.$slider.setAttribute('aria-valuetext', name);

    if (this.$tier.textContent !== name) this.#swapText(this.$tier, name, animateTier);
    this.$tier.classList.toggle('is-ultra', isUltra);

    this.#syncHeader();
  }

  #swapText(el, text, animate) {
    // 文字先同步写入，再播放纯装饰的入场动画（与顶部文字层同样的模糊淡入）
    el.textContent = text;
    if (!animate || this.#reducedMotion.matches || !el.animate) return;
    el.getAnimations().forEach(a => a.cancel());
    el.animate(
      [{ opacity: 0, transform: 'translateY(3px)', filter: 'blur(3px)' }, { opacity: 1, transform: 'translateY(0)', filter: 'blur(0)' }],
      { duration: 200, easing: 'cubic-bezier(0.2, 0, 0, 1)' }
    );
  }

  #syncHeader() {
    const isUltra = this.#index === this.#last;
    const showLabels = !isUltra && (this.#hoveringSlider || this.#dragging);
    const states = [
      [this.$hdrWarning, isUltra],
      [this.$hdrLabels, showLabels],
      [this.$hdrRest, !isUltra && !showLabels],
    ];
    for (const [layer, active] of states) {
      layer.classList.toggle('is-active', active);
      layer.setAttribute('aria-hidden', String(!active));
    }
  }

  #emit() {
    const detail = { index: this.#index, value: this.value, tier: this.#tierName() };
    this.dispatchEvent(new CustomEvent('input', { bubbles: true, composed: true, detail }));
    this.dispatchEvent(new CustomEvent('change', { bubbles: true, composed: true, detail }));
  }

  /* ======================= 最高档彩纸（Canvas 2D） ======================= */

  #fireConfetti() {
    if (this.#reducedMotion.matches || !this.#visible) return;
    const now = performance.now();
    if (now - this.#lastBurst < 350) return; // 快速重复进入时不连放
    this.#lastBurst = now;

    // 每次迸发时才按滑条尺寸加上四周的飞行空间来定画布大小
    const MX = 32, MY = 40;
    const sw = this.$slider.offsetWidth, sh = this.$slider.offsetHeight;
    if (!sw) return;
    const dpr = Math.min(2, devicePixelRatio || 1);
    const w = sw + MX * 2, h = sh + MY * 2;
    if (!this.#confettiBox || this.#confettiBox.w !== w || this.#confettiBox.h !== h || this.#confettiBox.dpr !== dpr) {
      this.$confetti.width = w * dpr;
      this.$confetti.height = h * dpr;
      this.$confetti.style.width = w + 'px';
      this.$confetti.style.height = h + 'px';
      this.#confettiBox = { w, h, dpr };
    }

    // 用计算样式取滑块当前的真实屏幕位置（弹簧动画中 style.left 只是目标值）
    const cx = (parseFloat(getComputedStyle(this.$knob).left) || sw / 2) + MX;
    const cy = sh / 2 + MY;
    // 一圈圆润的金色小圆点从滑块边缘弹出，约 0.2 秒内消散，无重力、无矩形碎片
    const COLORS = ['#ff9a3c', '#ff6a45', '#ffc27a', '#f0457a'];
    const R = 17; // 滑块半径，圆点从边缘而非中心生成
    const N = 20;
    for (let i = 0; i < N; i++) {
      const ang = (i / N) * Math.PI * 2 + (Math.random() - 0.5) * 0.35;
      const sp = 120 + Math.random() * 55;
      this.#confettiParts.push({
        x: cx + Math.cos(ang) * R,
        y: cy + Math.sin(ang) * R,
        vx: Math.cos(ang) * sp,
        vy: Math.sin(ang) * sp - 25,
        size: 5 + Math.random() * 1.5,
        life: 0,
        ttl: 0.26 + Math.random() * 0.1,
        color: COLORS[i % COLORS.length],
      });
    }
    if (!this.#confettiRaf) {
      this.#confettiLast = now;
      this.#confettiRaf = requestAnimationFrame(this.#confettiTick);
    }
    // 落位时给滑块一个很小的脉冲；拖动中不做（手指正控制着滑块）
    if (!this.#dragging && this.$knob.animate) {
      this.$knob.animate(
        [{ scale: '1' }, { scale: '1.05' }, { scale: '1' }],
        { duration: 180, easing: 'cubic-bezier(0.32, 0.72, 0, 1)' }
      );
    }
  }

  #confettiTick = (t) => {
    // 按 dt 推进并限幅：帧间隔不均时粒子也不会瞬移
    const dt = Math.min(0.032, Math.max(0, (t - this.#confettiLast) / 1000));
    this.#confettiLast = t;
    const box = this.#confettiBox;
    const ctx = this.$confetti.getContext('2d');
    if (!box) { this.#confettiRaf = 0; return; }
    ctx.setTransform(box.dpr, 0, 0, box.dpr, 0, 0);
    ctx.clearRect(0, 0, box.w, box.h);

    this.#confettiParts = this.#confettiParts.filter((p) => {
      p.life += dt;
      if (p.life >= p.ttl) return false;
      const damp = Math.exp(-6 * dt); // 与帧率无关的衰减：弹出后悬停
      p.vx *= damp;
      p.vy = p.vy * damp - 20 * dt;
      p.x += p.vx * dt;
      p.y += p.vy * dt;
      const k = p.life / p.ttl;
      ctx.globalAlpha = Math.pow(1 - k, 1.5);
      ctx.fillStyle = p.color;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.size / 2, 0, Math.PI * 2);
      ctx.fill();
      return true;
    });
    ctx.globalAlpha = 1;

    if (this.#confettiParts.length) {
      this.#confettiRaf = requestAnimationFrame(this.#confettiTick);
    } else {
      this.#confettiRaf = 0;
      ctx.clearRect(0, 0, box.w, box.h);
    }
  };

  #stopConfetti() {
    cancelAnimationFrame(this.#confettiRaf);
    this.#confettiRaf = 0;
    this.#confettiParts = [];
    if (this.#confettiBox) {
      const ctx = this.$confetti.getContext('2d');
      ctx.setTransform(this.#confettiBox.dpr, 0, 0, this.#confettiBox.dpr, 0, 0);
      ctx.clearRect(0, 0, this.#confettiBox.w, this.#confettiBox.h);
    }
  }

  /* ======================= 粒子流（Canvas 2D） ======================= */

  #sizeCanvas() {
    const dpr = Math.min(2, devicePixelRatio || 1);
    const w = this.$track.clientWidth;
    const h = this.$track.clientHeight;
    if (!w || !h) return;
    const b = this.#sparkBox;
    if (b && b.w === w && b.h === h && b.dpr === dpr) return;
    this.$canvas.width = w * dpr;
    this.$canvas.height = h * dpr;
    this.$canvas.style.width = w + 'px';
    this.$canvas.style.height = h + 'px';
    this.#sparkBox = { w, h, dpr };
    this.#seedParticles(w, h);
  }

  #seedParticles(w, h) {
    // 铺满整条轨道，填充区扩展到哪里粒子就已经在哪里：
    // 稀疏的柔和小点以恒定的较快速度向左流动，原地闪烁
    const base = Math.max(6, Math.round(w / 24));
    this.#baseCount = base;
    const count = Math.round(base * 1.8);   // 多出来的那部分只在最高档显现
    this.#particles = Array.from({ length: count }, () => ({
      t: 0,
      x: Math.random() * w,
      y: 4 + Math.random() * (h - 8),
      r: 0.8 + Math.random() * 0.9,
      phase: Math.random() * Math.PI * 2,
      twinkle: 2.5 + Math.random() * 4.5,
      flow: 85 + Math.random() * 50,
    }));
  }

  #startSparkles() {
    cancelAnimationFrame(this.#raf);
    this.#raf = 0;
    if (this.#reducedMotion.matches) {
      this.#drawSparkles(performance.now(), true);
      return;
    }
    this.#sparkLast = performance.now();
    const loop = (t) => {
      this.#drawSparkles(t);
      this.#raf = requestAnimationFrame(loop);
    };
    this.#raf = requestAnimationFrame(loop);
  }

  #drawSparkles(t, staticFrame = false) {
    if (!this.#sparkBox) return;
    const ctx = this.$canvas.getContext('2d');
    const { w, h, dpr } = this.#sparkBox;
    const dt = staticFrame ? 0 : Math.min(0.032, Math.max(0, (t - this.#sparkLast) / 1000));
    this.#sparkLast = t;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = '#fff6dc';
    const target = this.#index === this.#last ? 1 : 0;
    this.#energy = staticFrame ? target : this.#energy + (target - this.#energy) * Math.min(1, dt * 5);
    const e = this.#energy;
    const parts = this.#particles;
    for (let n = 0; n < parts.length; n++) {
      const extra = n >= this.#baseCount;
      if (extra && e < 0.02) continue;
      const p = parts[n];
      p.x -= p.flow * (1 + 1.1 * e) * dt;
      if (p.x < -3) p.x += w + 6;
      p.t += p.twinkle * (1 + 0.6 * e) * dt;
      // 平方正弦：大多不可见，偶尔明亮闪一下；静态帧用各自相位给出不均匀亮度
      const s = 0.5 + 0.5 * Math.sin(staticFrame ? p.phase * 3 : p.t + p.phase);
      let a = (0.06 + 0.74 * s * s) * (1 + 0.35 * e);
      if (a > 1) a = 1;
      ctx.globalAlpha = extra ? a * e : a;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r * (1 + 0.35 * e), 0, Math.PI * 2);
      ctx.fill();
    }
    ctx.globalAlpha = 1;
  }
}

customElements.define('gpt-effort-slider', GptEffortSlider);
</script>
```

---

## 2. EM / Expectiminimax：`claude-effort-slider`

原文件第 872–1547 行（包含 `<script>` 标签）；组件主体为第 873–1546 行。

```html
<script>
/* <claude-effort-slider> — Claude 风格的档位滑条（圆角矩形滑块 + 磁吸/速度弹簧 + 标签模糊换页 + 最高档像素场）
 * 改编自 zanwei/claude-model-selector（MIT License, Copyright (c) 2026 Zanwei Guo）：
 * 保留原作的轨道/填充/刻度/滑块（原生 range + 自绘滑块）、磁吸与弹簧、标签换页动画、像素场；
 * 去掉了触发按钮、弹出面板和帮助气泡，改为直接内嵌；档位数由 tiers（或 min/max）决定，
 * value 为实际数值（如 1~6）；配色跟随页面主题变量（--ac / --fg / --sub / --ln），像素场由紫改为金棕。
 * 事件：档位变化时触发 input，松手落位时触发 change，event.target.value 即当前数值。 */
(() => {
  const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));
  const smoothstep = (e0, e1, v) => { const x = clamp((v - e0) / (e1 - e0), 0, 1); return x * x * (3 - 2 * x); };
  const mix = (a, b, t) => a + (b - a) * t;
  const mixColor = (a, b, t) => `rgb(${Math.round(mix(a[0], b[0], t))} ${Math.round(mix(a[1], b[1], t))} ${Math.round(mix(a[2], b[2], t))})`;

  class ClaudeEffortSlider extends HTMLElement {
    static get observedAttributes() { return ['value']; }

    constructor() {
      super();
      this.attachShadow({ mode: 'open' });
      this._tiers = [];
      this._min = 1;
      this._max = 6;
      this._value = 0;          // 连续位置，0 ~ last
      this._levelIndex = 0;
      this._lastEmitIndex = -1;
      this._dragging = false;
      this._pointerSamples = [];
      this._springFrame = 0;
      this._canvasFrame = 0;
      this._labelFrame = 0;
      this._labelTimer = 0;
      this._lastCanvasFrame = 0;
      this._ultraStartedAt = 0;
      this._reveal = 0;
      this._isUltra = false;
      this._visible = false;
      this._reflectingValue = false;
      this._reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
      this._onReducedMotionChange = this._onReducedMotionChange.bind(this);

      this.shadowRoot.innerHTML = `
      <style>
        :host {
          /* 配色跟随页面主题变量（--ac / --fg / --sub / --ln），页面没有时用这里的暖棕默认值 */
          --effort-accent: var(--ac, #e2b25a);
          --effort-accent-deep: #c98a2e;
          --effort-text: var(--sub, #bfae92);
          --effort-text-strong: var(--fg, #f0e6d2);
          --effort-muted: #9a8a70;
          --effort-track: #3a2e22;
          --effort-track-edge: var(--ln, #4a3a28);
          --effort-track-fill: #55432d;
          --effort-tick: #8a7452;
          --effort-thumb: #fff8ea;
          --effort-progress: 0;
          --effort-thumb-w: 1.5rem;
          --effort-thumb-h: 1.625rem;
          --effort-track-pad: 1px;
          --effort-track-radius: 0.625rem;
          --ease-decay: cubic-bezier(0.2, 0, 0, 1);
          display: block;
          width: 100%;
          margin: 6px 0 2px;
          color: var(--effort-text);
          font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", "PingFang SC", "Noto Sans SC", system-ui, sans-serif;
          font-size: 14px;
          line-height: 1.4;
          -webkit-font-smoothing: antialiased;
          user-select: none;
          -webkit-user-select: none;
        }
        *, *::before, *::after { box-sizing: border-box; }
        .visually-hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }

        /* ---- 顶部：固定的“推理努力程度：” + 档位名（模糊换页） ---- */
        .header { display: flex; align-items: center; min-height: 1.375rem; }
        .title { display: flex; align-items: baseline; min-width: 0; font-size: 14px; line-height: 1.3; letter-spacing: -0.01em; white-space: nowrap; }
        .cap { color: var(--effort-text); }
        .cap:empty { display: none; }
        .level-stage { position: relative; display: inline-block; height: 1.3em; color: var(--effort-text-strong); font-weight: 600; line-height: inherit; vertical-align: baseline; }
        .sizer { visibility: hidden; white-space: nowrap; }
        .level-stage > span:not(.sizer) { position: absolute; top: 0; left: 0; line-height: inherit; white-space: nowrap; transform-origin: left center; }
        .level-current, .level-outgoing {
          opacity: 1; transform: translateY(0); filter: blur(0);
          transition-property: opacity, transform, filter, color;
          transition-duration: 180ms;
          transition-timing-function: cubic-bezier(0.2, 0, 0, 1);
        }
        .level-current { transition-delay: 24ms; }
        .level-current.is-preparing {
          opacity: 0; transform: translateY(var(--label-enter-y, 3px)); filter: blur(2px);
          transition-duration: 0ms; transition-delay: 0ms;
        }
        .level-outgoing { pointer-events: none; transition-delay: 0ms; }
        .level-outgoing.is-exiting { opacity: 0; transform: translateY(var(--label-exit-y, -3px)); filter: blur(2px); }
        :host([data-ultra]) .level-current { color: var(--effort-accent); }

        /* ---- 坐标轴文字：更快 … 更强；最高档时模糊换成提示文字 ---- */
        .axis { position: relative; height: 1.25rem; margin-top: 0.375rem; font-size: 0.8125rem; font-weight: 450; letter-spacing: -0.01em; color: var(--effort-muted); }
        .axis-layer {
          position: absolute; inset: 0; display: flex; align-items: center; justify-content: space-between;
          opacity: 0; translate: 0 3px; filter: blur(3px); pointer-events: none;
          transition: opacity 200ms cubic-bezier(0.2, 0, 0, 1), translate 200ms cubic-bezier(0.2, 0, 0, 1), filter 200ms cubic-bezier(0.2, 0, 0, 1);
        }
        .axis-layer.is-active { opacity: 1; translate: 0 0; filter: blur(0); }
        /* 最高档提示：字号、字重、字距、渐变都与 TD 滑条的“每步计算更久”保持一致 */
        .axis-warning { justify-content: center; }
        .axis-warning span {
          font-size: 14px; font-weight: 600; letter-spacing: -0.01em;
          background: linear-gradient(90deg, #ff9a3c, #ff5f6a);
          -webkit-background-clip: text; background-clip: text; color: transparent;
        }

        /* ---- 轨道 ---- */
        .track-shell { position: relative; height: 2.5rem; margin-top: 0.25rem; }
        .track {
          position: absolute; inset: 0.375rem 0; overflow: hidden;
          border-radius: var(--effort-track-radius);
          background-color: var(--effort-track);
          box-shadow: inset 0 0 0 1px var(--effort-track-edge);
        }
        .track-fill {
          position: absolute; z-index: 0; top: 0; bottom: 0; left: var(--effort-track-pad);
          width: calc((100% - (var(--effort-track-pad) * 2) - var(--effort-thumb-w)) * var(--effort-progress, 0) + (var(--effort-thumb-w) * 0.5));
          border-radius: calc(var(--effort-track-radius) - 1px) 0 0 calc(var(--effort-track-radius) - 1px);
          background: var(--effort-track-fill);
          pointer-events: none;
          transition: opacity 200ms var(--ease-decay);
        }
        :host([data-ultra]) .track-fill { opacity: 0; }
        .track::before {
          content: ""; position: absolute; z-index: 0; inset: 0; border-radius: inherit;
          background: linear-gradient(90deg, #3d3024 0%, #43342a 18%, #5a4128 32%, #7a5628 48%, #a1722d 68%, #c08a32 82%, #d49a3c 100%);
          opacity: 0; transition: opacity 340ms ease-in;
        }
        :host([data-ultra]) .track::before { opacity: 1; }
        .ultra-fallback, .pixel-field {
          position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; opacity: 0;
          transition: opacity 200ms var(--ease-decay);
        }
        .ultra-fallback { background: linear-gradient(90deg, #3d3024 0%, #43342a 18%, #5f4429 32%, #8a6029 48%, #b27c30 68%, #cc9136 82%, #dca443 100%); }
        :host([data-ultra][data-pixels-ready]) .pixel-field { opacity: 1; }
        .ticks {
          position: absolute; z-index: 1; inset: 0 calc(var(--effort-track-pad) + var(--effort-thumb-w) * 0.5);
          display: flex; align-items: center; justify-content: space-between; pointer-events: none;
        }
        .tick { width: 0.25rem; height: 0.25rem; border-radius: 999px; background: var(--effort-tick); opacity: 0.82; transition: opacity 180ms var(--ease-decay); }
        .tick:last-child { background: var(--effort-accent); opacity: 1; }
        :host([data-ultra]) .tick { opacity: 0; }

        .range {
          position: absolute; z-index: 3; inset: 0 var(--effort-track-pad);
          width: calc(100% - var(--effort-track-pad) * 2); height: 100%; margin: 0;
          appearance: none; -webkit-appearance: none; border: 0; outline: 0; background: transparent;
          cursor: ew-resize; touch-action: none;
        }
        .range::-webkit-slider-runnable-track { height: var(--effort-thumb-h); border: 0; background: transparent; }
        .range::-webkit-slider-thumb {
          width: var(--effort-thumb-w); height: var(--effort-thumb-h); margin-top: 0;
          appearance: none; -webkit-appearance: none;
          border: 1px solid rgba(0, 0, 0, 0.3); border-radius: 0.5rem; background: var(--effort-thumb);
          box-shadow: 0 1px 2px rgba(0, 0, 0, 0.35), 0 4px 10px rgba(0, 0, 0, 0.3);
          cursor: ew-resize; transition: transform 150ms ease-out;
        }
        .range::-moz-range-track { height: var(--effort-thumb-h); border: 0; background: transparent; }
        .range::-moz-range-progress { background: transparent; }
        .range::-moz-range-thumb {
          width: var(--effort-thumb-w); height: var(--effort-thumb-h);
          border: 1px solid rgba(0, 0, 0, 0.3); border-radius: 0.5rem; background: var(--effort-thumb);
          box-shadow: 0 1px 2px rgba(0, 0, 0, 0.35), 0 4px 10px rgba(0, 0, 0, 0.3);
          cursor: ew-resize; transition: transform 150ms ease-out;
        }
        .range:active::-webkit-slider-thumb { transform: scale(0.96); }
        .range:active::-moz-range-thumb { transform: scale(0.96); }
        .range:focus-visible::-webkit-slider-thumb { box-shadow: 0 0 0 3px color-mix(in srgb, var(--effort-accent) 40%, transparent), 0 1px 2px rgba(0, 0, 0, 0.35), 0 4px 10px rgba(0, 0, 0, 0.3); }
        .range:focus-visible::-moz-range-thumb { box-shadow: 0 0 0 3px color-mix(in srgb, var(--effort-accent) 40%, transparent), 0 1px 2px rgba(0, 0, 0, 0.35), 0 4px 10px rgba(0, 0, 0, 0.3); }

        @media (prefers-reduced-motion: reduce) {
          .level-current, .level-outgoing, .axis-layer, .track::before, .track-fill,
          .range::-webkit-slider-thumb, .range::-moz-range-thumb { transition-duration: 0.001ms; }
          :host([data-ultra]) .ultra-fallback { opacity: 1; }
          .pixel-field { display: none; }
        }
      </style>

      <div class="shell">
        <div class="header">
          <div class="title">
            <span class="cap"></span>
            <span class="level-stage" aria-live="polite" aria-atomic="true">
              <span class="sizer" aria-hidden="true"></span>
              <span class="level-outgoing" aria-hidden="true"></span>
              <span class="level-current"></span>
            </span>
          </div>
        </div>
        <div class="axis" aria-hidden="true">
          <div class="axis-layer axis-normal is-active"><span class="ax-l">更快</span><span class="ax-r">更强</span></div>
          <div class="axis-layer axis-warning"><span class="warn"></span></div>
        </div>
        <div class="track-shell">
          <div class="track" aria-hidden="true">
            <div class="track-fill"></div>
            <div class="ultra-fallback"></div>
            <canvas class="pixel-field"></canvas>
            <div class="ticks"></div>
          </div>
          <input class="range" type="range" min="0" max="5" step="0.001" value="0" aria-describedby="hint" />
          <span class="visually-hidden" id="hint">向左更快，向右更强。可拖动，也可用方向键调整。</span>
        </div>
      </div>
      `;

      const $ = (s) => this.shadowRoot.querySelector(s);
      this._input = $('.range');
      this._track = $('.track');
      this._ticks = $('.ticks');
      this._canvas = $('.pixel-field');
      this._cap = $('.cap');
      this._sizer = $('.sizer');
      this._currentLabel = $('.level-current');
      this._outgoingLabel = $('.level-outgoing');
      this._axisNormal = $('.axis-normal');
      this._axisWarning = $('.axis-warning');
      this._warn = $('.warn');
    }

    /* ---------- 档位与属性 ---------- */

    get _last() { return Math.max(1, this._max - this._min); }
    _tierName(i) { return this._tiers[i] ?? String(this._min + i); }

    get value() { return this._min + this._levelIndex; }
    set value(v) { this._setValue(clamp(Math.round(Number(v) - this._min), 0, this._last), { animateLabel: true, reflect: true }); }
    get tiers() { return this._tiers; }
    set tiers(arr) {
      this._tiers = Array.isArray(arr) ? arr.slice() : [];
      this._sizer.textContent = this._tiers.reduce((a, b) => (b.length > a.length ? b : a), '');
      if (this._input) {
        this._currentLabel.textContent = this._tierName(this._levelIndex);
        this._input.setAttribute('aria-valuetext', this._tierName(this._levelIndex));
      }
    }

    connectedCallback() {
      this._events?.abort();
      this._events = new AbortController();
      const { signal } = this._events;
      const num = (n, d) => { const v = parseInt(this.getAttribute(n), 10); return Number.isFinite(v) ? v : d; };
      this._min = num('min', 1);
      this._max = Math.max(this._min + 1, num('max', 6));
      this._input.max = String(this._last);
      this._input.setAttribute('aria-valuemin', String(this._min));
      this._input.setAttribute('aria-valuemax', String(this._max));
      this._input.setAttribute('aria-label', this.getAttribute('label') || '算法强度');
      const cap = this.getAttribute('caption');
      this._cap.textContent = cap ? cap + '：' : '';
      const warning = this.getAttribute('warning');
      this._warn.textContent = warning || '';
      this._hasWarning = !!warning;
      if (!this._sizer.textContent) this._sizer.textContent = Array.from({ length: this._last + 1 }, (_, i) => this._tierName(i)).reduce((a, b) => (b.length > a.length ? b : a), '');
      if (!this._ticks.children.length) {
        for (let i = 0; i <= this._last; i++) { const t = document.createElement('span'); t.className = 'tick'; this._ticks.appendChild(t); }
      }
      this._setValue(clamp(num('value', this._min) - this._min, 0, this._last), { animateLabel: false, reflect: false });
      this._lastEmitIndex = this._levelIndex;

      this._input.addEventListener('pointerdown', () => this._onPointerDown(), { signal });
      this._input.addEventListener('pointerup', () => this._onPointerUp(), { signal });
      this._input.addEventListener('pointercancel', () => this._onPointerUp(), { signal });
      this._input.addEventListener('input', () => this._onInput(), { signal });
      this._input.addEventListener('keydown', (e) => this._onKeyDown(e), { signal });
      this._reducedMotion.addEventListener?.('change', this._onReducedMotionChange);

      this._resizeObserver = new ResizeObserver(() => { this._resizeCanvas(); if (this._visible && this._isUltra) this._ensureCanvasLoop(); });
      this._resizeObserver.observe(this._track);
      // 不在屏幕上（含切到别的标签页）时停掉像素场循环，省电
      this._intersectionObserver = new IntersectionObserver((entries) => {
        const vis = entries[entries.length - 1].isIntersecting;
        if (vis === this._visible) return;
        this._visible = vis;
        if (vis) { this._resizeCanvas(); if (this._isUltra) this._ensureCanvasLoop(); }
        else { cancelAnimationFrame(this._canvasFrame); this._canvasFrame = 0; }
      });
      this._intersectionObserver.observe(this);
    }

    disconnectedCallback() {
      this._events?.abort();
      this._reducedMotion.removeEventListener?.('change', this._onReducedMotionChange);
      this._resizeObserver?.disconnect();
      this._intersectionObserver?.disconnect();
      cancelAnimationFrame(this._springFrame);
      cancelAnimationFrame(this._canvasFrame);
      cancelAnimationFrame(this._labelFrame);
      clearTimeout(this._labelTimer);
      this._springFrame = this._canvasFrame = this._labelFrame = this._labelTimer = 0;
      this._lastCanvasFrame = 0;
      this._visible = false;
      this._dragging = false;
      this._pointerSamples = [];
      this._currentLabel.classList.remove('is-preparing');
      this._outgoingLabel.classList.remove('is-exiting');
      this._outgoingLabel.textContent = '';
    }

    attributeChangedCallback(name, oldValue, newValue) {
      if (oldValue === newValue || name !== 'value' || this._reflectingValue || !this._events) return;
      const next = parseInt(newValue, 10);
      if (!Number.isFinite(next)) return;
      this._setValue(clamp(next - this._min, 0, this._last), { animateLabel: this.isConnected, reflect: false });
    }

    /* ---------- 交互 ---------- */

    _onPointerDown() {
      cancelAnimationFrame(this._springFrame);
      this._dragging = true;
      this._pointerSamples = [{ time: performance.now(), value: this._value }];
    }

    _onPointerUp() {
      if (!this._dragging) return;
      this._dragging = false;
      this._snapToNearest();
    }

    _onInput() {
      let next = Number.parseFloat(this._input.value);
      if (this._dragging) {
        next = this._applyMagnet(next);
        this._input.value = String(next);
        const now = performance.now();
        this._pointerSamples.push({ time: now, value: next });
        this._pointerSamples = this._pointerSamples.filter((s) => now - s.time < 90).slice(-5);
      }
      this._setValue(next, { animateLabel: true, reflect: false });
      this._emitInput();
    }

    // 越靠近刻度吸得越紧
    _applyMagnet(value) {
      const nearest = Math.round(value);
      const delta = value - nearest;
      const distance = Math.abs(delta);
      const radius = 0.5;
      if (distance < 0.001 || distance > radius) return value;
      const t = 1 - distance / radius;
      const strength = 0.68 + 0.42 * t;
      return value - delta * strength * t * t;
    }

    _onKeyDown(event) {
      const i = this._levelIndex;
      const targets = {
        ArrowLeft: i - 1, ArrowDown: i - 1, ArrowRight: i + 1, ArrowUp: i + 1,
        PageDown: i - 1, PageUp: i + 1, Home: 0, End: this._last,
      };
      if (!(event.key in targets)) return;
      event.preventDefault();
      this._setValue(clamp(targets[event.key], 0, this._last), { animateLabel: false, reflect: true });
      this._emitInput();
      this._emit('change');
    }

    _snapToNearest() {
      const target = Math.round(this._value);
      if (this._reducedMotion.matches || Math.abs(target - this._value) < 0.001) {
        this._setValue(target, { animateLabel: false, reflect: true });
        this._emitInput();
        this._emit('change');
        return;
      }
      let v0 = 0;
      if (this._pointerSamples.length >= 2) {
        const first = this._pointerSamples[0];
        const last = this._pointerSamples.at(-1);
        const elapsed = Math.max((last.time - first.time) / 1000, 0.016);
        v0 = clamp((last.value - first.value) / elapsed, -8, 8); // 带着松手时的速度冲向刻度
      }
      this._springTo(target, v0);
    }

    _springTo(target, initialVelocity) {
      cancelAnimationFrame(this._springFrame);
      let position = this._value;
      let velocity = initialVelocity;
      let prev = performance.now();
      const stiffness = 920, damping = 40;
      const step = (time) => {
        const dt = Math.min((time - prev) / 1000, 0.032);
        prev = time;
        velocity += (-stiffness * (position - target) - damping * velocity) * dt;
        position = clamp(position + velocity * dt, 0, this._last);
        this._setValue(position, { animateLabel: true, reflect: false });
        this._emitInput();
        if (Math.abs(position - target) < 0.001 && Math.abs(velocity) < 0.01) {
          this._springFrame = 0;
          this._setValue(target, { animateLabel: false, reflect: true });
          this._emitInput();
          this._emit('change');
          return;
        }
        this._springFrame = requestAnimationFrame(step);
      };
      this._springFrame = requestAnimationFrame(step);
    }

    _setValue(next, { animateLabel = true, reflect = false } = {}) {
      const safe = clamp(Number.isFinite(next) ? next : 0, 0, this._last);
      const nextIndex = clamp(Math.round(safe), 0, this._last);
      const prevIndex = this._levelIndex;
      this._value = safe;
      this._input.value = String(safe);
      this._input.setAttribute('aria-valuenow', String(this._min + nextIndex));
      this._input.setAttribute('aria-valuetext', this._tierName(nextIndex));
      this.style.setProperty('--effort-progress', String(safe / this._last));

      if (nextIndex !== prevIndex) {
        this._levelIndex = nextIndex;
        this._swapLabel(this._tierName(nextIndex), nextIndex > prevIndex, animateLabel);
      } else if (!this._currentLabel.textContent) {
        this._currentLabel.textContent = this._tierName(nextIndex);
      }
      this._setUltra(nextIndex === this._last);

      if (reflect) {
        this._reflectingValue = true;
        this.setAttribute('value', String(this._min + nextIndex));
        this._reflectingValue = false;
      }
    }

    // 旧档位名向上/下模糊淡出，新档位名从另一侧模糊淡入
    _swapLabel(nextLabel, forward, animate) {
      cancelAnimationFrame(this._labelFrame);
      this._labelFrame = 0;
      clearTimeout(this._labelTimer);
      const shouldAnimate = animate && !this._reducedMotion.matches && this.isConnected;
      const previousLabel = this._currentLabel.textContent;
      this._currentLabel.classList.remove('is-preparing');
      this._outgoingLabel.classList.remove('is-exiting');
      if (!shouldAnimate) {
        this._outgoingLabel.textContent = '';
        this._currentLabel.textContent = nextLabel;
        return;
      }
      this._outgoingLabel.textContent = previousLabel;
      this._currentLabel.textContent = nextLabel;
      this._currentLabel.style.setProperty('--label-enter-y', forward ? '3px' : '-3px');
      this._outgoingLabel.style.setProperty('--label-exit-y', forward ? '-3px' : '3px');
      this._currentLabel.classList.add('is-preparing');
      this._currentLabel.getBoundingClientRect(); // 强制样式刷新，让起始态生效
      this._labelFrame = requestAnimationFrame(() => {
        this._labelFrame = 0;
        this._currentLabel.classList.remove('is-preparing');
        this._outgoingLabel.classList.add('is-exiting');
      });
      this._labelTimer = setTimeout(() => {
        this._outgoingLabel.textContent = '';
        this._outgoingLabel.classList.remove('is-exiting');
      }, 200);
    }

    _setUltra(isUltra) {
      if (isUltra === this._isUltra) return;
      this._isUltra = isUltra;
      this.toggleAttribute('data-ultra', isUltra);
      // 最高档：坐标轴文字模糊换成提示文字（没设置提示文字时保持原样）
      const showWarn = isUltra && this._hasWarning;
      this._axisWarning.classList.toggle('is-active', showWarn);
      this._axisNormal.classList.toggle('is-active', !showWarn);
      this._axisWarning.setAttribute('aria-hidden', String(!showWarn));
      if (isUltra) {
        this.setAttribute('data-pixels-ready', '');
        this._reveal = this._reducedMotion.matches ? 1 : 0;
        this._ultraStartedAt = performance.now();
        this._ensureCanvasLoop();
      } else {
        this.removeAttribute('data-pixels-ready');
        this._reveal = 0;
        this._drawPixelField(performance.now());
      }
    }

    _onReducedMotionChange() {
      if (this._isUltra) {
        this.setAttribute('data-pixels-ready', '');
        this._reveal = this._reducedMotion.matches ? 1 : 0;
        this._ultraStartedAt = performance.now();
        this._ensureCanvasLoop();
      }
    }

    /* ---------- 像素场 ---------- */

    _resizeCanvas() {
      const rect = this._track.getBoundingClientRect();
      if (!rect.width || !rect.height) return;
      const ratio = Math.min(devicePixelRatio || 1, 2);
      const w = Math.round(rect.width * ratio), h = Math.round(rect.height * ratio);
      if (this._canvas.width !== w || this._canvas.height !== h) {
        this._canvas.width = w;
        this._canvas.height = h;
        this._canvas.style.width = rect.width + 'px';
        this._canvas.style.height = rect.height + 'px';
        this._drawPixelField(performance.now());
      }
    }

    _ensureCanvasLoop() {
      if (this._canvasFrame || !this._isUltra || this._reducedMotion.matches || !this._visible) {
        this._drawPixelField(performance.now());
        return;
      }
      const frame = (time) => {
        if (!this._isUltra || !this.isConnected || !this._visible) { this._canvasFrame = 0; return; }
        if (time - this._lastCanvasFrame >= 33) {
          this._lastCanvasFrame = time;
          this._reveal = smoothstep(0, 1, (time - this._ultraStartedAt) / 1000);
          this._drawPixelField(time);
        }
        this._canvasFrame = requestAnimationFrame(frame);
      };
      this._canvasFrame = requestAnimationFrame(frame);
    }

    _drawPixelField(time) {
      const ctx = this._canvas.getContext('2d');
      if (!ctx || !this._canvas.width || !this._canvas.height) return;
      const ratio = Math.min(devicePixelRatio || 1, 2);
      const width = this._canvas.width / ratio;
      const height = this._canvas.height / ratio;
      ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
      ctx.clearRect(0, 0, width, height);
      if (!this._isUltra) return;

      const reveal = this._reducedMotion.matches ? 1 : this._reveal;
      const frontier = 1 - reveal;
      const cell = width < 280 ? 5 : 6;
      const gap = 1.1;
      const columns = Math.ceil(width / cell);
      const rows = Math.ceil(height / cell);
      const elapsed = Math.max(0, time - this._ultraStartedAt);

      // 像素场配色：左端接近轨道底色（深棕），向右渐入琥珀 → 亮金（原作是灰 → 紫）
      const leftColor = [74, 58, 40];
      const deepAmber = [170, 118, 40];
      const deepMid = [180, 128, 44];
      const midAmber = [196, 144, 52];
      const softMid = [208, 160, 64];
      const softGold = [220, 176, 84];
      const paleGold = [232, 192, 104];
      const highlightColor = [246, 218, 140];
      const peakColor = [255, 238, 184];
      const tones = [deepAmber, deepAmber, deepMid, deepMid, midAmber, midAmber, midAmber, softMid, softMid, softGold, paleGold];

      const flowDuration = 4000;
      const rawFlow = elapsed / flowDuration;
      const flowCycle = Math.floor(rawFlow);
      const easedFlow = flowCycle + smoothstep(0, 1, rawFlow - flowCycle);

      ctx.save();
      ctx.beginPath();
      ctx.roundRect ? ctx.roundRect(0, 0, width, height, 10) : ctx.rect(0, 0, width, height);
      ctx.clip();

      for (let row = 0; row < rows; row += 1) {
        for (let column = 0; column < columns; column += 1) {
          const x = column * cell;
          const y = row * cell;
          const normalizedX = (x + cell * 0.5) / width;
          const revealAlpha = smoothstep(frontier - 0.1, frontier + 0.07, normalizedX);
          if (revealAlpha <= 0.002) continue;

          const goldAmount = smoothstep(0.1, 0.88, normalizedX);
          const fieldIntensity = smoothstep(0.04, 0.38, normalizedX);
          const depthBias = smoothstep(0.35, 0.95, normalizedX);

          const baseHash = Math.abs(Math.sin(column * 12.9898 + row * 78.233) * 43758.5453) % 1;
          const tempoHash = Math.abs(Math.sin(column * 7.13 + row * 19.41) * 19341.731) % 1;
          const phaseHash = Math.abs(Math.sin(column * 31.17 + row * 11.93) * 28437.123) % 1;
          const chromaHash = Math.abs(Math.sin(column * 9.47 + row * 67.13) * 15823.917) % 1;

          const period = 500 + tempoHash * 1500;
          const localTime = elapsed + phaseHash * period;
          const cycle = Math.floor(localTime / period);
          const cycleProgress = (localTime % period) / period;
          const cycleHash = Math.abs(Math.sin(column * 17.17 + row * 41.73 + cycle * 13.11) * 24634.6345) % 1;
          const widthHash = Math.abs(Math.sin(column * 5.37 + row * 29.11 + cycle * 7.43) * 17391.443) % 1;

          const pulseCenter = 0.2 + cycleHash * 0.55;
          const pulseWidth = 0.09 + widthHash * 0.08;
          const pulseDistance = (cycleProgress - pulseCenter) / pulseWidth;
          const pulseEnvelope = Math.exp(-pulseDistance * pulseDistance * 1.45);
          const activeCycle = cycleHash > 0.12 ? 1 : 0.26;
          const irregularFlicker = pulseEnvelope * activeCycle;

          const flowCoordinate = (normalizedX + easedFlow) * 9;
          const flowIndex = Math.floor(flowCoordinate);
          const flowProgress = smoothstep(0, 1, flowCoordinate - flowIndex);
          const flowHashA = Math.abs(Math.sin(flowIndex * 18.31 + row * 37.17) * 19283.173) % 1;
          const flowHashB = Math.abs(Math.sin((flowIndex + 1) * 18.31 + row * 37.17) * 19283.173) % 1;
          const clusterGate = smoothstep(0.46, 0.84, mix(flowHashA, flowHashB, flowProgress));
          const wavePhase = (normalizedX + easedFlow + row * 0.06 + baseHash * 0.02) * Math.PI * 2;
          const directionalWave = Math.pow(0.5 + 0.5 * Math.cos(wavePhase), 5);
          const directionalFlow = Math.max(clusterGate, directionalWave * 0.62);
          const flowingFlicker = Math.max(
            irregularFlicker * (0.48 + directionalFlow * 0.58),
            directionalFlow * (0.38 + baseHash * 0.28),
          );

          const revealGlow = reveal < 0.995
            ? Math.exp(-((normalizedX - frontier) ** 2) / 0.012) * (1 - smoothstep(0.7, 1, reveal))
            : 0;
          const lightAmount = Math.max(flowingFlicker, revealGlow * (0.4 + baseHash * 0.4));

          const peakHighlight = lightAmount > 0.4 && irregularFlicker > 0.16 && cycleHash > 0.26 && clusterGate > 0.04;
          const hottestHighlight = lightAmount > 0.68 && irregularFlicker > 0.3 && cycleHash > 0.48 && clusterGate > 0.12;
          const highlightAmount = peakHighlight ? 0.97 : clamp(lightAmount * (0.44 + cycleHash * 0.3), 0, 0.64);

          const toneDrift = baseHash * 0.28 + depthBias * 0.28 + cycleProgress * 0.38 + easedFlow * 0.18 + cycleHash * 0.2
            + Math.sin(elapsed * 0.00135 + phaseHash * Math.PI * 2) * 0.14;
          const tonePosition = (((toneDrift % 1) + 1) % 1) * tones.length;
          const toneIndex = Math.floor(tonePosition);
          const toneMix = tonePosition - toneIndex;
          const toneA = tones[toneIndex];
          const toneB = tones[(toneIndex + 1) % tones.length];
          const cellTone = [mix(toneA[0], toneB[0], toneMix), mix(toneA[1], toneB[1], toneMix), mix(toneA[2], toneB[2], toneMix)];

          const chromaNudge = (chromaHash - 0.5) * 10 + depthBias * 8;
          const variedGold = [
            clamp(cellTone[0] + chromaNudge * 0.5, 150, 250),
            clamp(cellTone[1] - depthBias * 8 + (baseHash - 0.5) * 8, 100, 205),
            clamp(cellTone[2] + (cycleHash - 0.5) * 8, 30, 130),
          ];
          const baseColor = [
            mix(leftColor[0], variedGold[0], goldAmount),
            mix(leftColor[1], variedGold[1], goldAmount),
            mix(leftColor[2], variedGold[2], goldAmount),
          ];
          const color = hottestHighlight ? mixColor(baseColor, peakColor, 0.95) : mixColor(baseColor, highlightColor, highlightAmount);

          const baseOpacity = 0.7 + baseHash * 0.2;
          ctx.globalAlpha = peakHighlight || hottestHighlight
            ? revealAlpha * fieldIntensity
            : revealAlpha * fieldIntensity * clamp(baseOpacity + flowingFlicker * 0.12, 0, 1);
          ctx.fillStyle = color;
          ctx.fillRect(x + gap * 0.5, y + gap * 0.5, cell - gap, cell - gap);
        }
      }
      ctx.restore();
      ctx.globalAlpha = 1;
    }

    /* ---------- 事件 ---------- */

    _emit(type) {
      this.dispatchEvent(new CustomEvent(type, {
        bubbles: true,
        composed: true,
        detail: { index: this._levelIndex, value: this.value, tier: this._tierName(this._levelIndex) },
      }));
    }

    // 档位（取整）真正变了才通知页面，拖动过程中不会刷屏
    _emitInput() {
      if (this._levelIndex === this._lastEmitIndex) return;
      this._lastEmitIndex = this._levelIndex;
      this._emit('input');
    }
  }

  if (!customElements.get('claude-effort-slider')) customElements.define('claude-effort-slider', ClaudeEffortSlider);
})();
</script>
```

---

## 3. 档位到实际搜索强度的映射

以下为原文件中被滑条档位直接读取的公共搜索配置、TD 搜索宽度配置，以及按 `level` 选择搜索行为的代码。

```js
// 原文件第 1597 行：EM 的搜索宽度、额外深度、残局库开关，以及 EM/TD 档位名称
const LV=[0,0,2,4,8,16,8],LVD=[0,0,0,0,0,0,1],LVDB=[0,0,0,0,1,1,1],LVE=['','低','中','高','超高','最大','极高'],LVT=['','低','中','高','超高','最大'];  // 档位 → 搜索宽度（1 = 只用评估函数，不展望）；LVD=1 表示在对手应对之后再多看一步（仅 EM 第 6 档）

// 原文件第 1601–1610 行：通用搜索计划读取 c.p.level，并据档位决定候选宽度和是否多看一步
const mkSearch=(after,before,W,D,DBL,exact)=>({
 plan(c){const{seqs,s}=c,w=W[c.p.level],deep=!!(D&&D[c.p.level]),db=!!(DBL&&DBL[c.p.level]),pre=seqs.map(o=>after(o.b,s,db));let bi=0;for(let i=1;i<pre.length;i++)if(pre[i]>pre[bi])bi=i;if(!w)return{bi};
  return{ord:pre.map((_,i)=>i).sort((a,b)=>pre[b]-pre[a]).slice(0,w),deep,db}},
 score(nb,s,deep,db){if(Rules.off(nb[s])===15)return 1e6;
  const ex=exact&&exact(nb,s,db);if(ex!=null)return ex;   // 走完后已是残局库里的局面：库里的值本身就是精确的，不必再往下展开
  // 多看一步：对手应对之后，我方对 21 种掷骰各取最佳走法的评估，再按概率平均（无合法走法时退回静态评估）
  const reply=bb=>{if(Rules.off(bb[1-s])===15)return -1e6;let t=0;for(const[a,d,k]of ROLLS){let e0=-1e18;for(const rb of Rules.genBoards(bb,s,[a,d])){const e=Rules.off(rb[s])===15?1e6:after(rb,s,db);if(e>e0)e0=e}if(e0<-1e17)e0=after(bb,s,db);t+=k*e0}return t/36};
  let v=0;for(const[a,d,k]of ROLLS){let e0=-1e18,bb=nb;for(const rb of Rules.genBoards(nb,1-s,[a,d])){const e=after(rb,1-s,db);if(e>e0){e0=e;bb=rb}}v+=k*(deep?reply(bb):before(bb,s,db))}return v/36}});
const pick=(p,val)=>{let best=-1e18,bi=p.ord[0];p.ord.forEach((i,k)=>{const v=val(k,i);if(v>best){best=v;bi=i}});return bi};
const chooser=S=>c=>{const p=S.plan(c);return p.ord?pick(p,(k,i)=>S.score(c.seqs[i].b,c.s,p.deep,p.db)):p.bi};

// 原文件第 1624 行：TD/GNUBG 的档位到候选搜索宽度映射
const nnAfter=(b,s)=>-nnEq(1-s,b),nnBefore=(b,s)=>nnEq(s,b),LVG=[0,0,2,4,8,16];  // TD 档位 → 搜索宽度：与 EM 前五档同为 2/4/8/16；实测宽度过 8 之后选择与“全候选搜索”几乎无差别
```

---

## 4. EM / TD 参数注册与设置面板接线

```js
// 原文件第 1647–1655 行：EM 与 TD 各自声明档位范围、默认值、滑条组件类型和档位名称
 emm:{name:'Expectiminimax 期望极小极大',desc:'我方走子取最大、骰子取期望、对手应对取最小，所以是 Expectiminimax（只有机会节点、没有对手的才叫 Expectimax）。评估函数是手写的：步数差、落单、连续封锁等。推理努力程度 1（低）只看走完后的盘面；2~5 档会对评估最高的 2 / 4 / 8 / 16 个候选走法，模拟对手的 21 种掷骰及其最佳应对；6 档（极高）取评估最高的 8 个候选，并在对手应对之后再多看一步（我方对 21 种掷骰各选最佳走法再评估），所以每步慢得多（计算在后台线程里进行，页面不会卡住）。4~6 档（超高、最大、极高）在双方棋子都回到家区的收尾局面里，会直接采用 GNUBG 残局库的精确胜率，代替手写估计。加倍与接受的阈值固定：估计胜率 ≥70% 时提议加倍，≥25% 时接受（胜率由评估分粗略换算）。同一局面同一档位，结果永远相同。',
  params:[{k:'level',l:'推理努力程度',min:1,max:6,step:1,def:3,fmt:v=>v+'/6 '+LVE[v],ui:'claude',tiers:LVE.slice(1),warning:'多推演一步，思考更久，棋力更强'}],
  choose:chooser(SEARCH.emm),
  double:c=>{const e=bearP(c.b,c.s),p=e>=0?e:winP(c.b,c.s);return p>=.7&&p<.92},take:c=>{const e=bearP(c.b,1-c.s);return(e>=0?1-e:winP(c.b,c.s))>=.25},
  accept:c=>{const e=bearP(c.b,c.roll);return c.k>=(e>=0?(c.roll===c.s?2*e-1:1-2*e):2*winP(c.b,c.s)-1)}},
 gnubg:{name:'GNUBG 神经网络（TD 学习）',desc:'用 GNU Backgammon 自带的神经网络评估局面：网络由 TD 学习（自我对弈）训练，经 C → WASM 在浏览器内运行（权重与特征计算来自 GNU Backgammon，GPL）。推理努力程度 1（低）只看走完后的盘面评分；2~5 档会在网络之外套一层与 Expectiminimax 相同的搜索：对评估最高的 2 / 4 / 8 / 16 个候选走法，模拟对手的 21 种掷骰及其最佳应对（实测宽度超过 8 之后，选择与“全部候选都搜”几乎相同，高档位主要是更稳）。出棋阶段用 GNUBG 的残局库（单边库 + 双边库，无损重新打包）给出精确值；浏览器不支持解压时退回网络估计。同一局面同一档位，结果永远相同。',
  params:[{k:'level',l:'推理努力程度',min:1,max:5,step:1,def:3,fmt:v=>v+'/5 '+LVT[v],ui:'gpt',tiers:LVT.slice(1)}],
  choose:chooser(SEARCH.gnubg),double:c=>{const p=nnOut(c.b[c.s],c.b[1-c.s])[0];return p>=.7&&p<.92},take:c=>nnOut(c.b[1-c.s],c.b[c.s])[0]<=.75,accept:c=>c.k>=nnEq(c.roll,c.b)*(c.roll===c.s?1:-1)}
};

// 原文件第 1802–1808 行：根据 ui 生成自定义滑条，并把 input 事件写回 c.p.level
/* ===== 设置面板（由算法注册表自动生成） ===== */
function buildCfg(i){const c=G.cfg[i],box=$('#cf'+i),a=ALGOS[c.id];
 box.innerHTML=`<label for="ty${i}">${NAME[i]}</label><select id="ty${i}">${Object.entries(ALGOS).map(([k,x])=>`<option value="${k}"${k===c.id?' selected':''}>${x.name}</option>`).join('')}</select>`+
  a.params.map(q=>q.ui?`<${q.ui}-effort-slider id="p${i}${q.k}" min="${q.min}" max="${q.max}" value="${c.p[q.k]}" caption="${q.l}" label="${NAME[i]}${q.l}" warning="${q.warning||''}"></${q.ui}-effort-slider>`:`<label for="p${i}${q.k}">${q.l}：<span id="v${i}${q.k}">${q.fmt(c.p[q.k])}</span></label><input type="range" id="p${i}${q.k}" min="${q.min}" max="${q.max}" step="${q.step}" value="${c.p[q.k]}">`).join('');
 $('#ty'+i).onchange=e=>{c.id=e.target.value;c.p=defP(c.id);G.run=false;clearTimeout(G.timer);buildCfg(i);say('设置已更改，算法不会自动行动，请点击“开始算法”或“单步”。');render()};
 a.params.forEach(q=>{if(q.ui)$('#p'+i+q.k).tiers=q.tiers;$('#p'+i+q.k).oninput=e=>{c.p[q.k]=+e.target.value;const v=$('#v'+i+q.k);if(v)v.textContent=q.fmt(+e.target.value)}});updDesc()}
function updDesc(){$('#algodesc').innerHTML=[...new Set(G.cfg.map(c=>c.id))].filter(id=>ALGOS[id].desc).map(id=>`<p class="hint"><b>${ALGOS[id].name}</b>：${ALGOS[id].desc}</p>`).join('')}
```
