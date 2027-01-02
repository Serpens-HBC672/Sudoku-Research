#!/usr/bin/env python3
"""Run the official pinned L3f formation generator, using its published native release."""
import argparse, json, os, sys
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument('upstream',type=Path);p.add_argument('output',type=Path)
p.add_argument('--target',choices=[256,512],type=int,default=256)
p.add_argument('--compress-temp',action='store_true')
a=p.parse_args()
root=a.upstream.resolve();out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
sys.path.insert(0,str(root))
# L3f example exactly as documented in upstream helpZH.md, not a new formation.
cfg=root/'docs_and_configs/patterns_config.json';data=json.loads(cfg.read_text())
data['L3f']={
 'category':'10 space',
 'valid pattern':['0x000000000fff0fff','0x0000000f0fff0ff0','0x000f000f0ff00ff0','0x000000f00fff0f0f','0x000000ff0fff0f00','0x00000f000fff00ff','0x00000f0f0fff00f0','0x00000ff00fff000f','0x000000f00fff0ff0','0x00000f000fff0ff0','0x00000ff00fff0f00','0x00000f000fff0f0f','0x00000f000fff00ff','0x00000fff0fff0000'],
 'target pos':'0xffffffffffffffff','canonical mode':'identity','seed boards':['0x100000001fff2fff','0x000000012fff1fff'],'extra steps':48
}
cfg.write_text(json.dumps(data,indent=2))
from Config import SingletonConfig,pattern_catalog
from engine_core.BookBuilder import start_build
from SignalHub import progress_signal
SingletonConfig().config.update(algorithm_mode='classic',advanced_algo=False,zmask_algo=False,compress=False,compress_temp_files=a.compress_temp,optimal_branch_only=False,direct_io=False,deletion_threshold=0.0,chunked_solve=False,success_rate_dtype='uint32',**{'4_spawn_rate':0.1})
print('CONFIG',pattern_catalog['L3f'],flush=True)
progress_signal.progress_updated.connect(lambda *args:print('PROGRESS',args,flush=True))
print('START',a.target,flush=True)
if not start_build('L3f',a.target.bit_length()-1,str(out/f'L3f_{a.target}_')):raise SystemExit('upstream build failed')
print('DONE',a.target,flush=True)
