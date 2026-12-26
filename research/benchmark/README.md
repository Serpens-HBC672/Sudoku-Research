# Sudoku Research

在 Actions → Sudoku Research → Run workflow 选择代码分支和题库。5 号为当前去重后的 SE 11+ 集合，6 号为 Hardest 1106。limit 为 0 时跑全库，正整数按 seed 无放回抽样。jobs 控制分片数量，最大 20。构建一次，每片单线程运行，可重跑失败任务。工作流只读仓库，结果从 report 任务的制品下载，长期研究请在制品过期前保存。

每题先用 Tdoku 验证唯一解。研究程序采用 logic_benchmark 的注册顺序和 search 接口，找不到逻辑动作时才单独请求 bruteForce 填入一格，再从头搜索。答案用于校验和显式兜底。每步检查已填数、候选及进展。评分按这条路径累计，可能与应用按权重排序的评级路径不同。耗时包含逐步校验，不含最初唯一性检查。

- results.csv 按原题号列出兜底次数、总步数、首次兜底前步数和停步时的空格及候选数。零兜底题的 prefix 为全部步数。se 与 logical_se 为全程与排除兜底后的峰值，us 为微秒。导入表格时请将 puzzle 设为文本。
- stalled.csv 收录用过兜底的题目，zero-step.csv 收录第一步即兜底的题目。纯逻辑成功以零兜底为准，SE 12 用于交叉核验。
- traces.jsonl 保存技巧序列和每次兜底前的盘面、候选掩码、从 1 开始的步骤号。原始 SE 权重以百分之一分为单位。
- techniques.csv 统计技巧总步数。verification.json 和 SUMMARY.md 记录版本、输入摘要、分布与耗时。

技巧更新后，在同一题库使用相同样本和种子重跑。解压两份制品后运行

```sh
python3 research/benchmark/compare.py old/results.csv new/results.csv > changes.csv
```

脚本按完整题面匹配，集合不一致时拒绝比较。区分新增纯逻辑解出、纯逻辑回归、兜底次数增加或减少。兜底次数受搜索顺序和选格策略影响。
