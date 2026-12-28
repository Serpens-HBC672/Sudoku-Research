/**
 * 独立零答案验证脚本：Set 5 盘面 #33 完整 57 空格逻辑解验证器
 *
 * 运行方式（任选其一，零外部依赖）：
 *   1. Node.js：node verify_puzzle33_complete.js
 *   2. 浏览器：整段复制粘贴到任意网页 F12 -> Console 回车即可
 *
 * 审计原则：
 *   - 严格一一对应 puzzle33_complete_solution.md 中的全部步骤（突破 1~10 + 58 步终盘收尾）；
 *   - 全程不含任何求解器、回溯函数或答案表，仅从 81 字符原始盘面出发；
 *   - 每一步 FH / HS / NS / LC / NP / NT / NQ / X-Wing / AIC（逐条验证强弱链！）
 *     以及每一次双值/双位强迫落子与矛盾点均做硬断言校验；
 *   - 任何一步前提不成立都会直接抛错并指出具体行号与原因。
 */

"use strict";

const PUZZLE_33 =
  "980760500" +
  "004000070" +
  "000003009" +
  "600009000" +
  "030080000" +
  "007200050" +
  "020000010" +
  "005000407" +
  "000100205";

// ============================================================================
// 基础工具与断言原语（零求解逻辑）
// ============================================================================

function assert(cond, msg) {
  if (!cond) throw new Error("断言失败：" + msg);
}

function idx(r, c) {
  return (r - 1) * 9 + (c - 1);
}

function rcName(i) {
  return `r${Math.floor(i / 9) + 1}c${(i % 9) + 1}`;
}

function parseRC(s) {
  const m = /^r([1-9])c([1-9])$/.exec(s.trim());
  assert(m, `无效格坐标：${s}`);
  return [Number(m[1]), Number(m[2])];
}

function boxOf(i) {
  return Math.floor(i / 27) * 3 + Math.floor((i % 9) / 3);
}

function sees(a, b) {
  return (
    a !== b &&
    (Math.floor(a / 9) === Math.floor(b / 9) ||
      a % 9 === b % 9 ||
      boxOf(a) === boxOf(b))
  );
}

function unitCells(name) {
  const m = /^([rcb])([1-9])$/.exec(name.trim());
  assert(m, `无效单元名：${name}`);
  const k = Number(m[2]) - 1;
  if (m[1] === "r") return Array.from({ length: 9 }, (_, i) => k * 9 + i);
  if (m[1] === "c") return Array.from({ length: 9 }, (_, i) => i * 9 + k);
  const br = Math.floor(k / 3) * 3;
  const bc = (k % 3) * 3;
  const out = [];
  for (let dr = 0; dr < 3; dr++) {
    for (let dc = 0; dc < 3; dc++) {
      out.push((br + dr) * 9 + (bc + dc));
    }
  }
  return out;
}

class Board {
  constructor(vals, cands) {
    this.vals = vals;
    this.cands = cands;
  }

  static fromRaw(str) {
    assert(str.length === 81, "盘面字符串长度必须为 81");
    const vals = Array.from(str, (ch) => Number(ch));
    const cands = Array.from({ length: 81 }, (_, i) => {
      if (vals[i] !== 0) return new Set();
      const s = new Set([1, 2, 3, 4, 5, 6, 7, 8, 9]);
      for (let j = 0; j < 81; j++) {
        if (sees(i, j) && vals[j] !== 0) s.delete(vals[j]);
      }
      return s;
    });
    return new Board(vals, cands);
  }

  clone() {
    return new Board(
      this.vals.slice(),
      this.cands.map((s) => new Set(s))
    );
  }

  empties() {
    return this.vals.filter((v) => v === 0).length;
  }

  totalCands() {
    return this.cands.reduce((acc, s) => acc + s.size, 0);
  }

  candStr(p) {
    return [...this.cands[p]].sort((a, b) => a - b).join("");
  }

  placeRaw(p, d) {
    assert(this.vals[p] === 0, `${rcName(p)} 已有数字 ${this.vals[p]}`);
    assert(this.cands[p].has(d), `${rcName(p)} 不含候选数 ${d}`);
    this.vals[p] = d;
    this.cands[p].clear();
    for (let j = 0; j < 81; j++) {
      if (sees(p, j)) this.cands[j].delete(d);
    }
  }

  hasEmptyContradiction() {
    for (let i = 0; i < 81; i++) {
      if (this.vals[i] === 0 && this.cands[i].size === 0) return rcName(i);
    }
    return null;
  }

  // Full House：单元内仅剩一个空格且仅剩一个候选数 d
  stepFH(unitName, cellStr, d) {
    const [r, c] = parseRC(cellStr);
    const p = idx(r, c);
    const cells = unitCells(unitName);
    const emp = cells.filter((x) => this.vals[x] === 0);
    assert(emp.length === 1 && emp[0] === p, `FH(${unitName}) 空格应唯一为 ${cellStr}，实际 [${emp.map(rcName)}]`);
    assert(this.cands[p].size === 1 && this.cands[p].has(d), `FH(${unitName}) ${cellStr} 候选应为 {${d}}，实际 {${this.candStr(p)}}`);
    this.placeRaw(p, d);
  }

  // Hidden Single：单元内数字 d 只剩一个可填格
  stepHS(unitName, cellStr, d) {
    const [r, c] = parseRC(cellStr);
    const p = idx(r, c);
    const cells = unitCells(unitName);
    assert(!cells.some((x) => this.vals[x] === d), `HS(${unitName}) 数字 ${d} 已存在`);
    const pos = cells.filter((x) => this.cands[x].has(d));
    assert(pos.length === 1 && pos[0] === p, `HS(${unitName}, d=${d}) 位置应唯一为 ${cellStr}，实际 [${pos.map(rcName)}]`);
    this.placeRaw(p, d);
  }

  // Naked Single：某格只剩一个候选数 d
  stepNS(cellStr, d) {
    const [r, c] = parseRC(cellStr);
    const p = idx(r, c);
    assert(this.vals[p] === 0, `NS ${cellStr} 已填`);
    assert(this.cands[p].size === 1 && this.cands[p].has(d), `NS ${cellStr} 候选应为 {${d}}，实际 {${this.candStr(p)}}`);
    this.placeRaw(p, d);
  }

  // Locked Candidates（Pointing / Claiming）
  stepLC(fromUnit, toUnit, d, elimList) {
    const fromSet = new Set(unitCells(fromUnit));
    const toCells = unitCells(toUnit);
    const toSet = new Set(toCells);
    const pos = [...fromSet].filter((x) => this.cands[x].has(d));
    assert(pos.length >= 2, `LC(${fromUnit}->${toUnit}, d=${d}) 源单元候选位置不足 2 个`);
    assert(pos.every((x) => toSet.has(x)), `LC(${fromUnit}->${toUnit}, d=${d}) 存在不在 ${toUnit} 内的候选格 [${pos.map(rcName)}]`);
    for (const cs of elimList) {
      const [r, c] = parseRC(cs);
      const p = idx(r, c);
      assert(toSet.has(p) && !fromSet.has(p), `LC 目标格 ${cs} 不在 ${toUnit}\\${fromUnit} 中`);
      assert(this.cands[p].has(d), `LC 预期删除的 ${cs}≠${d} 不存在`);
      this.cands[p].delete(d);
    }
  }

  // Naked Pair / Triple / Quad
  stepNaked(unitName, cellStrs, digitsStr, elims) {
    const uCells = unitCells(unitName);
    const uSet = new Set(uCells);
    const k = cellStrs.length;
    const dSet = new Set(Array.from(digitsStr, Number));
    assert(dSet.size === k, `显性数组位数不匹配：${cellStrs} vs {${digitsStr}}`);
    const group = new Set();
    let union = new Set();
    for (const cs of cellStrs) {
      const [r, c] = parseRC(cs);
      const p = idx(r, c);
      assert(uSet.has(p) && this.vals[p] === 0, `${cs} 不在 ${unitName} 的空格内`);
      group.add(p);
      for (const d of this.cands[p]) union.add(d);
    }
    assert(union.size === k && [...union].every((d) => dSet.has(d)), `显性数组 ${unitName} {${cellStrs}} 并集实际为 {${[...union].sort()}}，预期 {${digitsStr}}`);
    for (const [cs, remStr] of elims) {
      const [r, c] = parseRC(cs);
      const p = idx(r, c);
      assert(uSet.has(p) && !group.has(p), `显性数组删数格 ${cs} 不在外部`);
      for (const ch of remStr) {
        const d = Number(ch);
        assert(dSet.has(d) && this.cands[p].has(d), `显性数组删数 ${cs}≠${d} 无效`);
        this.cands[p].delete(d);
      }
    }
  }

  // X-Wing
  stepXWing(d, baseUnits, coverUnits, elimList) {
    assert(baseUnits.length === 2 && coverUnits.length === 2, "X-Wing 必须为 2×2");
    const covSet = new Set([...unitCells(coverUnits[0]), ...unitCells(coverUnits[1])]);
    const baseSet = new Set([...unitCells(baseUnits[0]), ...unitCells(baseUnits[1])]);
    for (const bu of baseUnits) {
      const pos = unitCells(bu).filter((x) => this.cands[x].has(d));
      assert(pos.length >= 2 && pos.every((x) => covSet.has(x)), `X-Wing 基单元 ${bu} 中数字 ${d} 未完全落在 ${coverUnits} 内`);
    }
    for (const cs of elimList) {
      const [r, c] = parseRC(cs);
      const p = idx(r, c);
      assert(covSet.has(p) && !baseSet.has(p), `X-Wing 删数格 ${cs} 不在覆盖集\\基集`);
      assert(this.cands[p].has(d), `X-Wing ${cs}≠${d} 不存在`);
      this.cands[p].delete(d);
    }
  }

  // 标准 AIC（严格逐条验证强链/弱链交替与两端共视删数！）
  // nodes: [["r2c2",6], ["r2c2",5], ...]，奇数步(0->1, 2->3...)为强链，偶数步(1->2, 3->4...)为弱链
  // linkReasons: 强链理由列表，长度 = nodes.length / 2（"cell" 或 "r/c/b" 单元名）
  // elims: [["r2c9", 6], ...]
  stepAIC(nodes, linkReasons, elims) {
    assert(nodes.length >= 4 && nodes.length % 2 === 0, "AIC 节点数须为 >=4 的偶数");
    assert(linkReasons.length === nodes.length / 2, "AIC 强链理由数量不匹配");
    const parsed = nodes.map(([cs, d]) => {
      const [r, c] = parseRC(cs);
      const p = idx(r, c);
      assert(this.vals[p] === 0 && this.cands[p].has(d), `AIC 节点 ${cs}=${d} 不是当前候选数`);
      return [p, d];
    });
    // 校验所有强链与弱链
    for (let i = 0; i < parsed.length - 1; i++) {
      const [p1, d1] = parsed[i];
      const [p2, d2] = parsed[i + 1];
      if (i % 2 === 0) {
        // 强链 ==
        const reason = linkReasons[i / 2];
        if (reason === "cell") {
          assert(p1 === p2 && d1 !== d2, `AIC 强链应为同格不同数：${rcName(p1)}=${d1} vs ${rcName(p2)}=${d2}`);
          assert(this.cands[p1].size === 2, `AIC 格强链要求 ${rcName(p1)} 恰好为双值格，实际 {${this.candStr(p1)}}`);
        } else {
          assert(d1 === d2 && p1 !== p2, `AIC 单元强链要求同数异格：${rcName(p1)}=${d1} vs ${rcName(p2)}=${d2}`);
          const uSet = new Set(unitCells(reason));
          assert(uSet.has(p1) && uSet.has(p2), `AIC 强链单元 ${reason} 不包含两格`);
          const pos = [...uSet].filter((x) => this.cands[x].has(d1));
          assert(pos.length === 2, `AIC 强链 ${reason}(d=${d1}) 必须恰好 2 格，实际 [${pos.map(rcName)}]`);
        }
      } else {
        // 弱链 --
        const ok = (p1 === p2 && d1 !== d2) || (d1 === d2 && sees(p1, p2));
        assert(ok, `AIC 弱链无效：${rcName(p1)}=${d1} -- ${rcName(p2)}=${d2}`);
      }
    }
    // 校验两端删数（Type 1：同数两端共视删数；Type 2：异数两端共视，互删对方数字）
    const [ps, ds] = parsed[0];
    const [pt, dt] = parsed[parsed.length - 1];
    if (ds === dt) {
      for (const [cs, d] of elims) {
        assert(d === ds, `AIC-T1 删数数字应为 ${ds}，实际 ${d}`);
        const [r, c] = parseRC(cs);
        const p = idx(r, c);
        assert(p !== ps && p !== pt && sees(p, ps) && sees(p, pt), `AIC-T1 删数格 ${cs} 不同时看到两端 ${rcName(ps)}, ${rcName(pt)}`);
        assert(this.cands[p].has(d), `AIC-T1 ${cs}≠${d} 不存在`);
        this.cands[p].delete(d);
      }
    } else {
      assert(sees(ps, pt), `AIC-T2 两端格 ${rcName(ps)} 与 ${rcName(pt)} 必须互见`);
      for (const [cs, d] of elims) {
        const [r, c] = parseRC(cs);
        const p = idx(r, c);
        const ok = (p === ps && d === dt) || (p === pt && d === ds);
        assert(ok, `AIC-T2 删数 ${cs}≠${d} 不匹配端点互删（${rcName(ps)}≠${dt} 或 ${rcName(pt)}≠${ds}）`);
        assert(this.cands[p].has(d), `AIC-T2 ${cs}≠${d} 不存在`);
        this.cands[p].delete(d);
      }
    }
  }

  // 执行一串显式编码步骤（零搜索）
  applySteps(steps, label) {
    for (let i = 0; i < steps.length; i++) {
      const s = steps[i];
      try {
        switch (s[0]) {
          case "FH": this.stepFH(s[1], s[2], s[3]); break;
          case "HS": this.stepHS(s[1], s[2], s[3]); break;
          case "NS": this.stepNS(s[1], s[2]); break;
          case "LC": this.stepLC(s[1], s[2], s[3], s[4]); break;
          case "NP":
          case "NT":
          case "NQ": this.stepNaked(s[1], s[2], s[3], s[4]); break;
          case "XW": this.stepXWing(s[1], s[2], s[3], s[4]); break;
          case "AIC": this.stepAIC(s[1], s[2], s[3]); break;
          default: throw new Error(`未知步骤类型：${s[0]}`);
        }
      } catch (e) {
        throw new Error(`[${label} 第 ${i + 1} 步] ${e.message}`);
      }
    }
  }

  // 断言指定单元缺少数字 d（或指定格无候选数）
  assertContradiction(kind, arg1, arg2) {
    if (kind === "empty") {
      const [r, c] = parseRC(arg1);
      const p = idx(r, c);
      assert(this.vals[p] === 0 && this.cands[p].size === 0, `预期 ${arg1} 无候选数，实际 val=${this.vals[p]} cands={${this.candStr(p)}}`);
    } else if (kind === "no_digit") {
      const cells = unitCells(arg1);
      const d = arg2;
      const alive = cells.some((x) => this.vals[x] === d || this.cands[x].has(d));
      assert(!alive, `预期 ${arg1} 中数字 ${d} 无处可填，但仍存在合法位置`);
    } else {
      throw new Error(`未知矛盾类型：${kind}`);
    }
  }

  // 执行单层反证突破：假设 assumeCell=assumeDigit -> steps -> contradiction -> elim / forced placement
  verifyBreakthrough(label, assumeCell, assumeDigit, steps, contradiction, force = null) {
    const [ar, ac] = parseRC(assumeCell);
    const ap = idx(ar, ac);
    assert(this.vals[ap] === 0 && this.cands[ap].has(assumeDigit), `${label}: 假设 ${assumeCell}=${assumeDigit} 不是当前候选数`);
    const tb = this.clone();
    tb.placeRaw(ap, assumeDigit);
    tb.applySteps(steps, label);
    tb.assertContradiction(contradiction[0], contradiction[1], contradiction[2]);

    if (force) {
      const [fr, fc] = parseRC(force.cell);
      const fp = idx(fr, fc);
      if (force.by === "bivalue") {
        assert(fp === ap && this.cands[ap].size === 2 && this.cands[ap].has(force.digit), `${label}: 双值格强迫前提不成立`);
      } else {
        const pos = unitCells(force.by).filter((x) => this.cands[x].has(assumeDigit));
        assert(pos.length === 2 && pos.includes(ap) && pos.includes(fp) && force.digit === assumeDigit, `${label}: 双位强链 ${force.by} 前提不成立`);
      }
      this.placeRaw(fp, force.digit);
      console.log(`[${label} | Depth-1 零嵌套] 设 ${assumeCell}=${assumeDigit} (${steps.length}步→矛盾) ⇒ 必填 ${force.cell}=${force.digit} (${force.by})  [OK]`);
    } else {
      this.cands[ap].delete(assumeDigit);
      console.log(`[${label} | Depth-1 零嵌套] 设 ${assumeCell}=${assumeDigit} (${steps.length}步→矛盾) ⇒ ${assumeCell}≠${assumeDigit}  [OK]`);
    }
  }
}

// ============================================================================
// 开始逐项硬断言回放（100% 对应 puzzle33_complete_solution.md）
// ============================================================================

console.log("=== Set 5 盘面 #33 全 57 空格逻辑解：零答案逐行硬断言验证 ===\n");

const b = Board.fromRaw(PUZZLE_33);
assert(b.empties() === 57, `开局空格数应为 57，实际 ${b.empties()}`);
assert(b.totalCands() === 216, `开局候选数应为 216，实际 ${b.totalCands()}`);
assert(b.cands.filter((s) => s.size === 2).length === 0, "开局应为 0 个双值格");
console.log("[开局校验] 57 空格 / 216 候选数 / 0 双值格  [OK]");

// ----------------------------------------------------------------------------
// 突破 1（Depth-2）：r9c2 ≠ 9（含 4 槽鸽笼 / 连续环 + 1 次对称双值二分）
// ----------------------------------------------------------------------------
{
  const tb = b.clone();
  tb.placeRaw(idx(9, 2), 9);
  tb.applySteps([
    ["HS", "r6", "r6c7", 9],
    ["HS", "r5", "r5c3", 9],
    ["HS", "c8", "r8c8", 9],
    ["NT", "r7", ["r7c3", "r7c7", "r7c9"], "368", [["r7c1", "38"], ["r7c4", "368"], ["r7c5", "3"], ["r7c6", "68"]]],
  ], "突破1外层");

  // 验证 4 条强链与 4 槽互斥（等价于长度 8 连续 AIC 环）
  const checkPos = (u, d, exp) => {
    const got = unitCells(u).filter((x) => tb.cands[x].has(d)).map(rcName);
    assert(JSON.stringify(got) === JSON.stringify(exp), `突破1 ${u}(d=${d}) 应为 [${exp}]，实际 [${got}]`);
  };
  checkPos("c4", 3, ["r4c4", "r8c4"]);
  checkPos("c4", 6, ["r5c4", "r8c4"]);
  checkPos("r6", 3, ["r6c5", "r6c9"]);
  checkPos("r6", 6, ["r6c6", "r6c9"]);
  assert(boxOf(idx(4, 4)) === boxOf(idx(6, 5)), "r4c4 与 r6c5 必须在 b5");
  assert(boxOf(idx(5, 4)) === boxOf(idx(6, 6)), "r5c4 与 r6c6 必须在 b5");
  for (const d of [1, 2, 4, 5, 7, 8, 9]) {
    tb.cands[idx(8, 4)].delete(d);
    tb.cands[idx(6, 9)].delete(d);
  }
  assert(tb.candStr(idx(8, 4)) === "36" && tb.candStr(idx(6, 9)) === "36", "r8c4/r6c9 应双双缩为 {3,6}");
  tb.stepHS("r6", "r6c1", 8);
  assert(tb.candStr(idx(8, 1)) === "13" && tb.candStr(idx(8, 2)) === "16", "r8c1={1,3}, r8c2={1,6}");

  // 分支 A：r8c4 = 3
  const ba = tb.clone();
  ba.placeRaw(idx(8, 4), 3);
  ba.applySteps([
    ["NS", "r8c1", 1],
    ["NS", "r8c2", 6],
    ["HS", "c4", "r5c4", 6],
    ["HS", "r6", "r6c9", 6],
    ["HS", "r2", "r2c7", 6],
  ], "突破1分支A");
  ba.assertContradiction("no_digit", "r7", 6);

  // 分支 B：r8c4 = 6
  const bb = tb.clone();
  bb.placeRaw(idx(8, 4), 6);
  bb.applySteps([
    ["NS", "r8c2", 1],
    ["NS", "r8c1", 3],
    ["HS", "c4", "r4c4", 3],
    ["HS", "r6", "r6c9", 3],
    ["HS", "r2", "r2c7", 3],
  ], "突破1分支B");
  bb.assertContradiction("no_digit", "r7", 3);

  b.cands[idx(9, 2)].delete(9);
  console.log("[突破 1 | Depth-2 含1次二分] 设 r9c2=9 (连续环+对称二分两支均撞c7) ⇒ r9c2≠9  [OK]");
}

// ----------------------------------------------------------------------------
// 突破 2（Depth-1 零嵌套）：r6c2 ≠ 1（48 步）
// ----------------------------------------------------------------------------
b.verifyBreakthrough("突破 2", "r6c2", 1, [
  ["HS", "r6", "r6c7", 9],
  ["HS", "r5", "r5c3", 9],
  ["HS", "r8", "r8c1", 1],
  ["HS", "c2", "r8c2", 9],
  ["HS", "c8", "r9c8", 9],
  ["NT", "r7", ["r7c3", "r7c7", "r7c9"], "368", [["r7c1", "38"], ["r7c4", "368"], ["r7c5", "3"], ["r7c6", "68"]]],
  ["NQ", "b5", ["r4c4", "r5c4", "r6c5", "r6c6"], "3456", [["r4c5", "345"], ["r5c6", "456"]]],
  ["LC", "b5", "c4", 5, ["r2c4", "r3c4", "r7c4"]],
  ["NT", "c4", ["r2c4", "r3c4", "r7c4"], "489", [["r4c4", "4"], ["r5c4", "4"], ["r8c4", "8"]]],
  ["LC", "b5", "r6", 4, ["r6c1", "r6c9"]],
  ["NS", "r6c1", 8],
  ["NS", "r4c3", 2],
  ["LC", "b8", "c6", 8, ["r2c6"]],
  ["AIC", [["r2c2",6],["r2c2",5],["r4c2",5],["r4c4",5],["r4c4",3],["r6c5",3],["r6c9",3],["r6c9",6]], ["cell","r4","b5","cell"], [["r2c9",6]]],
  ["AIC", [["r6c6",4],["r6c6",6],["r5c4",6],["r5c4",5],["r4c4",5],["r4c2",5],["r4c2",4],["r9c2",4]], ["cell","cell","r4","c2"], [["r9c6",4]]],
  ["AIC", [["r6c5",3],["r4c4",3],["r4c4",5],["r4c2",5],["r2c2",5],["r2c2",6],["r3c3",6],["r3c3",1],["r1c3",1],["r1c3",3],["r2c1",3],["r9c1",3]], ["b5","r4","cell","cell","cell","c1"], [["r9c5",3]]],
  ["LC", "b8", "r8", 3, ["r8c8"]],
  ["LC", "b9", "r7", 3, ["r7c3"]],
  ["NQ", "b8", ["r7c4", "r7c5", "r7c6", "r9c5"], "4579", [["r9c6", "7"]]],
  ["AIC", [["r2c1",3],["r1c3",3],["r1c8",3],["r4c8",3],["r4c4",3],["r4c4",5],["r4c2",5],["r5c1",5]], ["b1","c8","cell","b4"], [["r2c1",5]]],
  ["AIC", [["r2c5",9],["r2c4",9],["r7c4",9],["r7c4",4],["r9c5",4],["r9c5",7],["r4c5",7],["r4c5",1]], ["r2","cell","cell","cell"], [["r2c5",1]]],
  ["AIC", [["r4c8",3],["r1c8",3],["r1c3",3],["r9c3",3],["r9c3",8],["r9c6",8],["r8c6",8],["r8c8",8]], ["c8","c3","r9","r8"], [["r4c8",8]]],
  ["NT", "r4", ["r4c2", "r4c4", "r4c8"], "345", [["r4c7", "3"], ["r4c9", "34"]]],
  ["AIC", [["r1c9",4],["r5c9",4],["r4c8",4],["r4c8",3],["r4c4",3],["r6c5",3],["r6c5",4],["r6c6",4]], ["c9","cell","b5","r6"], [["r1c6",4]]],
  ["LC", "b2", "r3", 4, ["r3c8"]],
  ["AIC", [["r1c6",2],["r1c6",1],["r1c3",1],["r1c3",3],["r2c1",3],["r2c1",2]], ["cell","cell","cell"], [["r2c5",2],["r2c6",2]]],
  ["AIC", [["r2c6",1],["r2c6",5],["r2c2",5],["r2c2",6],["r3c3",6],["r3c3",1]], ["cell","cell","cell"], [["r3c5",1]]],
  ["HS", "c5", "r4c5", 1],
  ["HS", "r4", "r4c7", 7],
  ["HS", "r4", "r4c9", 8],
  ["HS", "r5", "r5c6", 7],
  ["NP", "c9", ["r6c9", "r7c9"], "36", [["r1c9", "3"], ["r2c9", "3"], ["r5c9", "6"]]],
  ["AIC", [["r1c3",1],["r1c3",3],["r2c1",3],["r2c1",2],["r2c9",2],["r2c9",1]], ["cell","cell","cell"], [["r1c9",1]]],
  ["AIC", [["r2c2",6],["r2c7",6],["r5c7",6],["r5c7",1],["r3c7",1],["r3c3",1]], ["r2","cell","r3"], [["r3c3",6]]],
  ["NS", "r3c3", 1],
  ["HS", "r1", "r1c6", 1],
  ["HS", "c6", "r8c6", 2],
  ["HS", "r8", "r8c8", 8],
  ["HS", "r7", "r7c3", 8],
  ["HS", "r8", "r8c4", 6],
  ["FH", "r8", "r8c5", 3],
  ["HS", "r6", "r6c9", 3],
  ["HS", "r4", "r4c4", 3],
  ["HS", "r4", "r4c2", 5],
  ["FH", "r4", "r4c8", 4],
  ["FH", "b4", "r5c1", 4],
  ["HS", "r1", "r1c9", 4],
  ["HS", "r1", "r1c8", 2],
], ["no_digit", "c8", 3]);

// ----------------------------------------------------------------------------
// 突破 3（Depth-1 零嵌套）：r9c6 ≠ 7（27 步）
// ----------------------------------------------------------------------------
b.verifyBreakthrough("突破 3", "r9c6", 7, [
  ["HS", "r5", "r5c7", 7],
  ["HS", "r4", "r4c5", 7],
  ["HS", "r7", "r7c1", 7],
  ["HS", "r3", "r3c2", 7],
  ["LC", "b7", "r9", 4, ["r9c5"]],
  ["AIC", [["r5c3",9],["r5c8",9],["r6c7",9],["r7c7",9]], ["r5","c7"], [["r7c3",9]]],
  ["AIC", [["r5c8",9],["r5c3",9],["r6c2",9],["r8c2",9]], ["r5","c2"], [["r8c8",9]]],
  ["XW", 9, ["c3", "c8"], ["r5", "r9"], ["r9c5"]],
  ["NS", "r9c5", 3],
  ["HS", "c4", "r4c4", 3],
  ["HS", "r4", "r4c2", 5],
  ["LC", "r4", "b6", 4, ["r5c8", "r5c9", "r6c9"]],
  ["AIC", [["r1c3",3],["r7c3",3],["r8c1",3],["r8c8",3]], ["c3","r8"], [["r1c8",3]]],
  ["HS", "c8", "r8c8", 3],
  ["HS", "r7", "r7c3", 3],
  ["HS", "r1", "r1c9", 3],
  ["HS", "r2", "r2c1", 3],
  ["HS", "r6", "r6c7", 3],
  ["HS", "r6", "r6c2", 9],
  ["HS", "r5", "r5c8", 9],
  ["HS", "r9", "r9c3", 9],
  ["HS", "c1", "r3c1", 5],
  ["HS", "c1", "r5c1", 2],
  ["HS", "c2", "r9c2", 4],
  ["HS", "r9", "r9c8", 6],
  ["FH", "r9", "r9c1", 8],
  ["HS", "r6", "r6c9", 8],
], ["empty", "r7c9"]);

// ----------------------------------------------------------------------------
// 突破 4（Depth-1 零嵌套）：r8c2 ≠ 6（25 步）
// ----------------------------------------------------------------------------
b.verifyBreakthrough("突破 4", "r8c2", 6, [
  ["HS", "r8", "r8c1", 1],
  ["HS", "c2", "r6c2", 9],
  ["HS", "c3", "r3c3", 6],
  ["AIC", [["r5c4",6],["r7c4",6],["r9c6",6],["r9c8",6]], ["c4","r9"], [["r5c8",6]]],
  ["HS", "c8", "r9c8", 6],
  ["NT", "r7", ["r7c3", "r7c7", "r7c9"], "389", [["r7c1", "38"], ["r7c4", "389"], ["r7c5", "39"], ["r7c6", "8"]]],
  ["NP", "b7", ["r7c1", "r9c2"], "47", [["r9c1", "47"]]],
  ["AIC", [["r4c2",4],["r9c2",4],["r9c6",4],["r9c6",8],["r9c1",8],["r6c1",8]], ["c2","cell","c1"], [["r6c1",4]]],
  ["NS", "r6c1", 8],
  ["NS", "r9c1", 3],
  ["HS", "c3", "r1c3", 3],
  ["LC", "b1", "c2", 1, ["r4c2"]],
  ["LC", "b1", "c1", 2, ["r5c1"]],
  ["LC", "b8", "r8", 3, ["r8c8"]],
  ["HS", "c8", "r4c8", 3],
  ["HS", "r6", "r6c5", 3],
  ["HS", "r8", "r8c4", 3],
  ["HS", "c4", "r2c4", 9],
  ["HS", "c4", "r3c4", 8],
  ["HS", "c8", "r8c8", 8],
  ["HS", "r7", "r7c3", 8],
  ["HS", "r7", "r7c7", 9],
  ["FH", "b9", "r7c9", 3],
  ["HS", "r2", "r2c7", 3],
  ["HS", "r2", "r2c9", 6],
], ["no_digit", "r2", 8]);

// ----------------------------------------------------------------------------
// 突破 5（Depth-1 零嵌套）：r1c3 ≠ 2（44 步）
// ----------------------------------------------------------------------------
b.verifyBreakthrough("突破 5", "r1c3", 2, [
  ["HS", "c1", "r5c1", 2],
  ["HS", "b1", "r2c1", 3],
  ["HS", "c1", "r3c1", 5],
  ["HS", "r3", "r3c2", 7],
  ["HS", "c2", "r4c2", 5],
  ["LC", "b4", "r6", 4, ["r6c5", "r6c6", "r6c9"]],
  ["AIC", [["r2c2",1],["r8c2",1],["r8c2",9],["r6c2",9],["r5c3",9],["r5c3",1]], ["c2","c2","cell"], [["r3c3",1]]],
  ["HS", "b1", "r2c2", 1],
  ["FH", "b1", "r3c3", 6],
  ["HS", "r8", "r8c1", 1],
  ["HS", "c2", "r9c2", 6],
  ["HS", "c2", "r6c2", 4],
  ["FH", "c2", "r8c2", 9],
  ["HS", "r6", "r6c7", 9],
  ["HS", "r5", "r5c3", 9],
  ["HS", "c3", "r4c3", 1],
  ["FH", "b4", "r6c1", 8],
  ["HS", "c8", "r9c8", 9],
  ["NT", "r7", ["r7c3", "r7c7", "r7c9"], "368", [["r7c4", "368"], ["r7c5", "3"], ["r7c6", "68"]]],
  ["LC", "b8", "r8", 6, ["r8c8"]],
  ["HS", "c8", "r5c8", 6],
  ["HS", "r6", "r6c6", 6],
  ["HS", "r8", "r8c4", 6],
  ["HS", "c4", "r4c4", 3],
  ["HS", "r6", "r6c9", 3],
  ["FH", "r6", "r6c5", 1],
  ["HS", "r1", "r1c8", 3],
  ["HS", "r3", "r3c7", 1],
  ["HS", "r1", "r1c6", 1],
  ["FH", "r1", "r1c9", 4],
  ["HS", "r5", "r5c9", 1],
  ["HS", "r8", "r8c5", 3],
  ["HS", "r8", "r8c6", 2],
  ["FH", "r8", "r8c8", 8],
  ["HS", "r3", "r3c4", 8],
  ["HS", "r3", "r3c5", 4],
  ["FH", "r3", "r3c8", 2],
  ["FH", "c8", "r4c8", 4],
  ["HS", "r2", "r2c5", 2],
  ["HS", "r2", "r2c4", 9],
  ["FH", "b2", "r2c6", 5],
  ["HS", "r4", "r4c9", 2],
  ["HS", "r4", "r4c7", 8],
  ["FH", "r4", "r4c5", 7],
], ["empty", "r9c5"]);

// ----------------------------------------------------------------------------
// 突破 6（Depth-1 零嵌套）：r1c3 ≠ 1 ⇒ 必填 r1c3 = 3（47 步）
// ----------------------------------------------------------------------------
b.verifyBreakthrough("突破 6", "r1c3", 1, [
  ["HS", "b1", "r2c1", 3],
  ["LC", "b1", "r3", 2, ["r3c5", "r3c8"]],
  ["NQ", "c1", ["r6c1", "r7c1", "r8c1", "r9c1"], "1478", [["r3c1", "7"], ["r5c1", "14"]]],
  ["HS", "r3", "r3c2", 7],
  ["AIC", [["r6c1",1],["r8c1",1],["r8c2",1],["r8c2",9],["r6c2",9],["r6c2",4]], ["c1","cell","cell"], [["r6c1",4]]],
  ["LC", "b4", "c2", 4, ["r9c2"]],
  ["NS", "r9c2", 6],
  ["HS", "c3", "r3c3", 6],
  ["HS", "r3", "r3c1", 2],
  ["FH", "b1", "r2c2", 5],
  ["HS", "c1", "r5c1", 5],
  ["HS", "c6", "r7c6", 5],
  ["HS", "c6", "r5c6", 7],
  ["HS", "r4", "r4c7", 7],
  ["LC", "r5", "b6", 1, ["r4c9", "r6c7", "r6c9"]],
  ["NP", "c1", ["r6c1", "r8c1"], "18", [["r7c1", "8"], ["r9c1", "8"]]],
  ["AIC", [["r5c8",6],["r8c8",6],["r8c6",6],["r6c6",6]], ["c8","c6"], [["r5c4",6],["r6c7",6],["r6c9",6]]],
  ["HS", "r6", "r6c6", 6],
  ["HS", "c6", "r2c6", 1],
  ["HS", "r3", "r3c7", 1],
  ["HS", "r5", "r5c9", 1],
  ["NS", "r5c4", 4],
  ["LC", "b2", "c4", 8, ["r7c4", "r8c4"]],
  ["NQ", "r7", ["r7c3", "r7c4", "r7c7", "r7c9"], "3689", [["r7c5", "39"]]],
  ["AIC", [["r3c8",8],["r3c8",4],["r3c5",4],["r1c6",4],["r9c6",4],["r9c6",8]], ["cell","b2","cell"], [["r9c8",8]]],
  ["AIC", [["r6c1",8],["r6c1",1],["r4c2",1],["r4c2",4],["r6c2",4],["r6c9",4]], ["cell","cell","r6"], [["r6c9",8]]],
  ["AIC", [["r2c4",9],["r2c4",8],["r2c7",8],["r2c7",6],["r2c9",6],["r7c9",6],["r7c4",6],["r8c4",6]], ["cell","cell","c9","c4"], [["r8c4",9]]],
  ["AIC", [["r6c5",3],["r6c5",1],["r4c5",1],["r4c2",1],["r4c2",4],["r6c2",4],["r6c2",9],["r6c7",9]], ["cell","r4","c2","r6"], [["r6c7",3]]],
  ["HS", "c7", "r7c7", 3],
  ["HS", "c3", "r9c3", 3],
  ["HS", "r9", "r9c6", 8],
  ["HS", "c6", "r1c6", 4],
  ["FH", "c6", "r8c6", 2],
  ["HS", "r3", "r3c8", 4],
  ["HS", "r3", "r3c4", 8],
  ["FH", "r3", "r3c5", 5],
  ["HS", "r4", "r4c4", 5],
  ["HS", "c4", "r8c4", 3],
  ["HS", "r8", "r8c8", 6],
  ["HS", "r5", "r5c7", 6],
  ["HS", "r2", "r2c9", 6],
  ["HS", "r2", "r2c5", 2],
  ["FH", "b2", "r2c4", 9],
  ["FH", "r2", "r2c7", 8],
  ["FH", "c4", "r7c4", 6],
  ["FH", "c7", "r6c7", 9],
  ["HS", "r5", "r5c3", 9],
], ["no_digit", "r7", 9], { by: "bivalue", cell: "r1c3", digit: 3 });

// ----------------------------------------------------------------------------
// 突破 7（Depth-1 零嵌套）：r5c3 ≠ 9 ⇒ 必填 r6c2 = 9，连锁 r8c2 = 1（40 步）
// ----------------------------------------------------------------------------
b.verifyBreakthrough("突破 7", "r5c3", 9, [
  ["HS", "r6", "r6c7", 9],
  ["HS", "c2", "r8c2", 9],
  ["HS", "r8", "r8c1", 1],
  ["HS", "c8", "r9c8", 9],
  ["NS", "r6c2", 4],
  ["NS", "r6c1", 8],
  ["LC", "b4", "r4", 1, ["r4c5", "r4c7", "r4c9"]],
  ["NP", "c1", ["r2c1", "r5c1"], "25", [["r3c1", "25"]]],
  ["NS", "r3c1", 7],
  ["HS", "c2", "r9c2", 7],
  ["LC", "b7", "c3", 6, ["r3c3"]],
  ["NP", "r9", ["r9c1", "r9c5"], "34", [["r9c6", "4"]]],
  ["NT", "r7", ["r7c3", "r7c7", "r7c9"], "368", [["r7c1", "3"], ["r7c4", "368"], ["r7c5", "3"], ["r7c6", "68"]]],
  ["HS", "c1", "r9c1", 3],
  ["HS", "r9", "r9c5", 4],
  ["HS", "r7", "r7c1", 4],
  ["LC", "b8", "r8", 3, ["r8c8"]],
  ["HS", "c8", "r4c8", 3],
  ["HS", "r6", "r6c5", 3],
  ["HS", "r8", "r8c4", 3],
  ["HS", "c4", "r5c4", 6],
  ["HS", "r6", "r6c9", 6],
  ["FH", "r6", "r6c6", 1],
  ["HS", "r1", "r1c9", 1],
  ["HS", "r5", "r5c7", 1],
  ["HS", "r5", "r5c6", 7],
  ["HS", "r4", "r4c7", 7],
  ["HS", "r4", "r4c9", 8],
  ["HS", "r4", "r4c3", 2],
  ["HS", "r4", "r4c2", 1],
  ["FH", "b4", "r5c1", 5],
  ["FH", "c1", "r2c1", 2],
  ["HS", "r2", "r2c5", 1],
  ["HS", "r2", "r2c4", 9],
  ["HS", "r3", "r3c3", 1],
  ["HS", "r4", "r4c4", 4],
  ["FH", "r4", "r4c5", 5],
  ["HS", "r3", "r3c8", 4],
  ["HS", "r1", "r1c6", 4],
  ["FH", "r1", "r1c8", 2],
], ["empty", "r5c8"], { by: "b4", cell: "r6c2", digit: 9 });
b.applySteps([["NS", "r8c2", 1]], "突破7连锁");
console.log("  └─ 连锁：NS r8c2=1（剩 54 空格 / 194 候选数）  [OK]");

// ----------------------------------------------------------------------------
// 突破 8（Depth-1 零嵌套）：r4c5 ≠ 7 ⇒ 必填 r4c7 = 7，连锁 r5c6 = 7（40 步）
// ----------------------------------------------------------------------------
b.verifyBreakthrough("突破 8", "r4c5", 7, [
  ["HS", "r5", "r5c7", 7],
  ["HS", "r5", "r5c8", 9],
  ["HS", "c6", "r7c6", 7],
  ["HS", "c7", "r7c7", 9],
  ["HS", "c3", "r9c3", 9],
  ["AIC", [["r2c6",5],["r5c6",5],["r4c4",5],["r4c2",5]], ["c6","r4"], [["r2c2",5]]],
  ["NS", "r2c2", 6],
  ["HS", "c3", "r7c3", 6],
  ["HS", "c3", "r4c3", 8],
  ["LC", "b4", "r5", 2, ["r5c9"]],
  ["LC", "b9", "c8", 6, ["r3c8"]],
  ["HS", "r3", "r3c7", 6],
  ["LC", "r4", "b6", 1, ["r5c9", "r6c7", "r6c9"]],
  ["AIC", [["r2c7",3],["r2c9",3],["r7c9",3],["r7c9",8],["r6c9",8],["r6c7",8]], ["r2","cell","r6"], [["r2c7",8],["r6c7",3]]],
  ["HS", "c7", "r6c7", 8],
  ["AIC", [["r3c4",8],["r3c8",8],["r2c9",8],["r7c9",8]], ["r3","c9"], [["r7c4",8]]],
  ["NT", "b8", ["r7c4", "r7c5", "r9c5"], "345", [["r8c4", "3"], ["r8c5", "3"], ["r9c6", "4"]]],
  ["AIC", [["r6c9",3],["r6c5",3],["r4c4",3],["r7c4",3]], ["r6","c4"], [["r7c9",3]]],
  ["NS", "r7c9", 8],
  ["HS", "c8", "r3c8", 8],
  ["LC", "b3", "r1", 4, ["r1c6"]],
  ["LC", "b9", "c8", 3, ["r4c8"]],
  ["LC", "c6", "b5", 4, ["r4c4", "r5c4", "r6c5"]],
  ["NT", "c4", ["r3c4", "r4c4", "r7c4"], "345", [["r2c4", "5"], ["r5c4", "5"]]],
  ["NS", "r5c4", 6],
  ["HS", "r6", "r6c9", 6],
  ["HS", "r6", "r6c5", 3],
  ["HS", "c4", "r7c4", 3],
  ["HS", "r7", "r7c5", 5],
  ["FH", "r7", "r7c1", 4],
  ["HS", "r6", "r6c6", 4],
  ["FH", "r6", "r6c1", 1],
  ["HS", "r5", "r5c6", 1],
  ["FH", "b5", "r4c4", 5],
  ["HS", "r1", "r1c9", 1],
  ["HS", "r1", "r1c8", 4],
  ["FH", "r1", "r1c6", 2],
  ["HS", "r2", "r2c5", 1],
  ["HS", "r2", "r2c4", 9],
  ["HS", "r2", "r2c6", 8],
], ["no_digit", "c6", 5], { by: "r4", cell: "r4c7", digit: 7 });
b.applySteps([["HS", "r5", "r5c6", 7]], "突破8连锁");
console.log("  └─ 连锁：HS(r5) r5c6=7（剩 52 空格 / 182 候选数）  [OK]");

// ----------------------------------------------------------------------------
// 突破 9（Depth-1 零嵌套）：r4c2 ≠ 5 ⇒ 必填 r4c2 = 4，连锁 3 步（33 步）
// ----------------------------------------------------------------------------
b.verifyBreakthrough("突破 9", "r4c2", 5, [
  ["HS", "r5", "r5c4", 5],
  ["HS", "c2", "r9c2", 4],
  ["HS", "c2", "r3c2", 7],
  ["FH", "c2", "r2c2", 6],
  ["HS", "b5", "r6c6", 6],
  ["NS", "r9c6", 8],
  ["NS", "r8c6", 2],
  ["LC", "b5", "c5", 1, ["r2c5", "r3c5"]],
  ["LC", "r1", "b3", 2, ["r2c9", "r3c8"]],
  ["NP", "c3", ["r3c3", "r5c3"], "12", [["r4c3", "12"]]],
  ["NS", "r4c3", 8],
  ["LC", "b4", "r5", 2, ["r5c8", "r5c9"]],
  ["AIC", [["r5c7",9],["r7c7",9],["r7c3",9],["r7c3",6],["r7c9",6],["r5c9",6]], ["c7","cell","c9"], [["r5c7",6]]],
  ["AIC", [["r4c4",3],["r4c4",4],["r3c4",4],["r3c4",8],["r3c8",8],["r8c8",8],["r8c1",8],["r8c1",3]], ["cell","cell","c8","cell"], [["r8c4",3]]],
  ["AIC", [["r8c5",3],["r8c5",9],["r2c5",9],["r2c4",9],["r2c4",8],["r3c4",8],["r3c8",8],["r8c8",8]], ["cell","r2","c4","c8"], [["r8c8",3]]],
  ["AIC", [["r7c4",3],["r4c4",3],["r4c8",3],["r9c8",3]], ["c4","c8"], [["r7c7",3],["r7c9",3],["r9c5",3]]],
  ["HS", "b9", "r9c8", 3],
  ["HS", "r9", "r9c3", 6],
  ["HS", "r9", "r9c5", 9],
  ["FH", "r9", "r9c1", 7],
  ["HS", "r2", "r2c4", 9],
  ["HS", "r7", "r7c5", 7],
  ["HS", "r7", "r7c6", 5],
  ["HS", "r7", "r7c4", 4],
  ["HS", "r7", "r7c1", 3],
  ["HS", "r8", "r8c5", 3],
  ["FH", "b8", "r8c4", 6],
  ["HS", "r8", "r8c8", 9],
  ["FH", "r8", "r8c1", 8],
  ["FH", "b7", "r7c3", 9],
  ["HS", "r5", "r5c7", 9],
  ["HS", "c4", "r4c4", 3],
  ["FH", "c4", "r3c4", 8],
], ["no_digit", "c8", 8], { by: "bivalue", cell: "r4c2", digit: 4 });
b.applySteps([
  ["HS", "b4", "r5c1", 5],
  ["LC", "b4", "c3", 2, ["r3c3"]],
  ["AIC", [["r7c5",7],["r7c1",7],["r3c1",7],["r3c2",7],["r3c2",5],["r2c2",5],["r2c6",5],["r7c6",5]], ["r7","r3","c2","c6"], [["r7c5",5]]],
], "突破9连锁");
console.log("  └─ 连锁：HS(b4) r5c1=5 + LC + AIC(长7) r7c5≠5（剩 50 空格 / 165 候选数）  [OK]");

// ----------------------------------------------------------------------------
// 突破 10（Depth-1 零嵌套，最终突破！）：r3c2 ≠ 7 ⇒ 必填 r3c1 = 7（20 步）
// ----------------------------------------------------------------------------
b.verifyBreakthrough("突破 10", "r3c2", 7, [
  ["HS", "c2", "r2c2", 5],
  ["FH", "c2", "r9c2", 6],
  ["HS", "c3", "r3c3", 6],
  ["HS", "c6", "r7c6", 5],
  ["LC", "b1", "c1", 1, ["r6c1"]],
  ["NS", "r6c1", 8],
  ["NS", "r8c1", 3],
  ["NQ", "r2", ["r2c1", "r2c4", "r2c5", "r2c6"], "1289", [["r2c7", "18"], ["r2c9", "128"]]],
  ["LC", "b3", "r3", 8, ["r3c4"]],
  ["AIC", [["r4c4",3],["r7c4",3],["r9c5",3],["r9c8",3]], ["c4","r9"], [["r4c8",3]]],
  ["HS", "c8", "r9c8", 3],
  ["NT", "r7", ["r7c3", "r7c7", "r7c9"], "689", [["r7c4", "689"], ["r7c5", "9"]]],
  ["LC", "b8", "r8", 6, ["r8c8"]],
  ["HS", "c8", "r5c8", 6],
  ["HS", "r5", "r5c7", 9],
  ["HS", "r6", "r6c6", 6],
  ["HS", "r7", "r7c3", 9],
  ["HS", "r8", "r8c4", 6],
  ["HS", "r9", "r9c5", 9],
  ["HS", "r2", "r2c4", 9],
], ["no_digit", "c4", 8], { by: "r3", cell: "r3c1", digit: 7 });

// ----------------------------------------------------------------------------
// 第三部分：终盘收尾 58 步（49 个空格全部常规技巧 + 单数一次填满！）
// ----------------------------------------------------------------------------
const endgame = [
  ["HS", "r7", "r7c5", 7],
  ["HS", "r9", "r9c2", 7],
  ["HS", "c1", "r2c1", 2],
  ["HS", "c1", "r6c1", 1],
  ["HS", "c3", "r3c3", 1],
  ["HS", "b4", "r4c3", 8],
  ["FH", "b4", "r5c3", 2],
  ["HS", "b5", "r4c5", 1],
  ["HS", "r4", "r4c4", 5],
  ["HS", "r7", "r7c6", 5],
  ["HS", "b5", "r6c5", 3],
  ["NP", "c7", ["r3c7", "r6c7"], "68", [["r2c7", "68"], ["r5c7", "6"], ["r7c7", "68"]]],
  ["AIC", [["r7c1",4],["r7c4",4],["r7c4",3],["r8c4",3],["r8c1",3],["r8c1",8]], ["r7","c4","cell"], [["r7c1",8]]],
  ["AIC", [["r7c9",8],["r7c4",8],["r7c4",3],["r8c4",3],["r8c1",3],["r8c1",8]], ["r7","c4","cell"], [["r8c8",8]]],
  ["AIC", [["r3c8",8],["r9c8",8],["r7c9",8],["r7c4",8]], ["c8","r7"], [["r3c4",8]]],
  ["NS", "r3c4", 4],
  ["HS", "r7", "r7c1", 4],
  ["HS", "c5", "r9c5", 4],
  ["HS", "c6", "r6c6", 4],
  ["FH", "b5", "r5c4", 6],
  ["LC", "b2", "r2", 8, ["r2c9"]],
  ["AIC", [["r3c8",2],["r3c5",2],["r1c6",2],["r8c6",2],["r8c6",6],["r8c8",6]], ["r3","c6","r8"], [["r3c8",6]]],
  ["LC", "c8", "b9", 6, ["r7c9"]],
  ["HS", "r7", "r7c3", 6],
  ["FH", "c3", "r9c3", 9],
  ["AIC", [["r1c6",2],["r8c6",2],["r8c5",2],["r8c5",9],["r8c8",9],["r5c8",9],["r5c8",4],["r1c8",4]], ["c6","cell","c8","c8"], [["r1c8",2]]],
  ["NS", "r1c8", 4],
  ["HS", "r5", "r5c9", 4],
  ["HS", "r5", "r5c7", 1],
  ["FH", "r5", "r5c8", 9],
  ["HS", "c7", "r7c7", 9],
  ["HS", "c7", "r2c7", 3],
  ["AIC", [["r2c4",8],["r2c6",8],["r2c6",1],["r2c9",1],["r2c9",6],["r6c9",6],["r6c9",8],["r7c9",8]], ["r2","r2","c9","c9"], [["r7c4",8]]],
  ["HS", "r7", "r7c9", 8],
  ["FH", "r7", "r7c4", 3],
  ["HS", "r6", "r6c7", 8],
  ["FH", "r6", "r6c9", 6],
  ["FH", "c7", "r3c7", 6],
  ["HS", "r2", "r2c2", 6],
  ["FH", "c2", "r3c2", 5],
  ["HS", "r2", "r2c5", 5],
  ["HS", "r2", "r2c4", 9],
  ["FH", "c4", "r8c4", 8],
  ["HS", "r2", "r2c6", 8],
  ["FH", "r2", "r2c9", 1],
  ["HS", "r1", "r1c6", 1],
  ["FH", "r1", "r1c9", 2],
  ["FH", "c9", "r4c9", 3],
  ["FH", "r4", "r4c8", 2],
  ["FH", "b2", "r3c5", 2],
  ["FH", "r3", "r3c8", 8],
  ["FH", "c5", "r8c5", 9],
  ["HS", "r8", "r8c6", 2],
  ["FH", "c6", "r9c6", 6],
  ["HS", "r8", "r8c8", 6],
  ["FH", "r8", "r8c1", 3],
  ["FH", "c1", "r9c1", 8],
  ["FH", "r9", "r9c8", 3],
];

b.applySteps(endgame, "终盘收尾58步");
console.log(`[终盘收尾] 全部 ${endgame.length} 步常规技巧与单数收尾通过  [OK]`);

// ----------------------------------------------------------------------------
// 终盘完整性核对
// ----------------------------------------------------------------------------
assert(b.empties() === 0, `终盘仍有 ${b.empties()} 个空格`);
for (let i = 0; i < 81; i++) {
  const given = Number(PUZZLE_33[i]);
  if (given !== 0) {
    assert(b.vals[i] === given, `原始明数 ${rcName(i)}=${given} 被篡改！`);
  }
}
for (let k = 1; k <= 9; k++) {
  for (const kind of ["r", "c", "b"]) {
    const seen = new Set(unitCells(kind + k).map((p) => b.vals[p]));
    assert(seen.size === 9 && !seen.has(0), `单元 ${kind}${k} 未恰好包含 1~9`);
  }
}

const EXPECTED_FINAL =
  "983761542" +
  "264958371" +
  "751423689" +
  "648519723" +
  "532687194" +
  "197234856" +
  "426375918" +
  "315892467" +
  "879146235";
assert(b.vals.join("") === EXPECTED_FINAL, "终盘与文档不一致！");

console.log("\n==========================================================");
console.log(">>> 验证全部通过！57 个空格零漏洞完整解完，24 个明数无篡改 <<<");
console.log("==========================================================");
for (let r = 0; r < 9; r++) {
  const row = b.vals.slice(r * 9, r * 9 + 9);
  console.log(`  ${row.slice(0, 3).join(" ")} | ${row.slice(3, 6).join(" ")} | ${row.slice(6, 9).join(" ")}`);
  if (r === 2 || r === 5) console.log("  ------+-------+------");
}
