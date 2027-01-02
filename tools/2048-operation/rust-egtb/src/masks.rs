// GPL-3.0-only; derived from game-difficulty/2048EndgameTablebase @ 02a13cfd.
#[inline(always)] pub fn get_23_mask(b:u64)->u64{ for m in [0xff00fff0,0xfff00ff00000000,0xf00ff00ff,0xff00ff00f0000000,0xfff0ff0000000000,0xff00ff000f0000,0xf000ff00ff00,0xff0fff] {if b&m==m{return m}} 0}
#[inline(always)] pub fn get_22_mask(b:u64)->u64{ for m in [0xff00ff0000000000,0x00ff00ff00000000,0x00000000ff00ff00,0x0000000000ff00ff] {if b&m==m{return m}} 0}
#[inline(always)] pub fn get_21_mask(b:u64)->u64{ for m in [0xff00f00000000000,0x00ff000f00000000,0x00000000f000ff00,0x00000000000f00ff] {if b&m==m{return m}} 0}
#[inline(always)] pub fn get_20_mask(b:u64)->u64{ for m in [0xff00,0xff000000000000,0xf000f,0xf000f00000000000,0xff00000000000000,0xf000f00000000,0xf000f000,0xff] {if b&m==m{return m}} 0}
#[inline(always)] pub fn check_corner(board:u64, masked_count:u8)->i32 {
if masked_count == 6 {
for m in [0xf000fff0ff,0xff0fff000f000000,0xff0fff0000000f,0xf0000000fff0ff00,0xf0ff00ff00f00000,0xf00000fff00ff,0xff00fff00000f000,0xf00ff00ff0f] {if board&m==m{return -600}}
for m in [0xf0000000ff0fff00,0xfff0ff0000000f,0xf0000000fff0ff,0xff0fff0000000f00,0xff00ff0f0000f000,0xf0ff00ff000000f0,0xf000000ff00ff0f,0xf0000f0ff00ff] {if board&m==m{return -500}}
for m in [0xf00000fff0ff,0xff0fff00000f0000,0xff00ff00000f0f,0xf0f00000ff00ff00,0xf0ff00fff0000000,0xf0f000000ff00ff,0xff00ff000000f0f0,0xfff00ff0f] {if board&m==m{return -1600}}
for m in [0xff0fff0f,0xf0fff0ff00000000,0xff000000ff00ff,0xff00ff000000ff00,0xff0fff0f00000000,0xff00ff000000ff,0xff000000ff00ff00,0xf0fff0ff] {if board&m==m{return -2400}}
for m in [0xffff0ff,0xff0ffff000000000,0xff00ff00f0000f,0xf0000f00ff00ff00,0xf0ff0fff00000000,0xf00f000ff00ff,0xff00ff000f00f000,0xfff0ff0f] {if board&m==m{return 600}}
}
if masked_count == 4 {
for m in [0xff00f00f,0xff00f00000000f,0xfff00f,0xff000f000000f000,0xf00000000f00ff00,0xf00f00ff00000000,0xf00fff0000000000,0xf000000f000ff] {if board&m==m{return 3000}}
for m in [0xf000f000f00f,0xf000ff00f,0xfff000000000f000,0xf00000000000fff0,0xf00f000f000f0000,0xf00ff000f0000000,0xf000000000fff,0xfff00000000000f] {if board&m==m{return 800}}
for m in [0xff000000f000f000,0xf000f000000ff,0xf000f0ff,0xff0f000f00000000,0xf000f0000000ff00,0xf0fff00000000000,0xfff0f,0xff0000000f000f] {if board&m==m{return 1600}}
}
if masked_count == 3 || masked_count == 4 {
for m in [0xf00000000f00f,0xf00f00000000000f,0xf00000000000f00f,0xf00f00000000f000] {if board&m==m{return 3000}}
for m in [0xf0000000000f00f,0xf000000000f00f,0xf0000000000ff000,0xf000000f0000f000,0xf00f0000000000f0,0xf00f000000000f00,0xf0000f000000f,0xff0000000000f] {if board&m==m{return 2000}}
}
if masked_count == 3 {
for m in [0xff00f,0xf000f00f,0xf00000000000ff00,0xff0000000000f000,0xf00ff00000000000,0xf00f000f00000000,0xff00000000000f,0xf0000000000ff] {if board&m==m{return 1000}}
}
0}
