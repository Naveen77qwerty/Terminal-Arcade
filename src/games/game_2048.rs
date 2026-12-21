use crossterm::event::KeyCode;
pub struct Game2048 { pub board: [[u32;4];4], pub over: bool, pub won: bool, seed:u32 }
impl Default for Game2048 { fn default()->Self { let mut g=Self{board:[[0;4];4],over:false,won:false,seed:7}; g.spawn(); g.spawn(); g } }
impl Game2048 {
 pub fn reset(&mut self){*self=Self::default()}
 fn spawn(&mut self){for _ in 0..16 { self.seed=self.seed.wrapping_mul(1664525).wrapping_add(1013904223); let n=(self.seed as usize)%16; if self.board[n/4][n%4]==0 {self.board[n/4][n%4]=if self.seed%10==0{4}else{2};return} }}
 pub fn move_dir(&mut self,key:KeyCode){let mut changed=false; for i in 0..4 {let mut line=[0;4];for j in 0..4 {let (r,c)=match key {KeyCode::Left=>(i,j),KeyCode::Right=>(i,3-j),KeyCode::Up=>(j,i),_=>(3-j,i)};line[j]=self.board[r][c];} let old=line;let vals:Vec<u32>=line.iter().copied().filter(|x|*x>0).collect();let mut out=Vec::new();let mut k=0;while k<vals.len(){if k+1<vals.len()&&vals[k]==vals[k+1]{out.push(vals[k]*2);k+=2}else{out.push(vals[k]);k+=1}} for j in 0..4 {line[j]=*out.get(j).unwrap_or(&0)} changed|=line!=old;for j in 0..4{let(r,c)=match key{KeyCode::Left=>(i,j),KeyCode::Right=>(i,3-j),KeyCode::Up=>(j,i),_=>(3-j,i)};self.board[r][c]=line[j];}} if changed{self.spawn()} self.won|=self.board.iter().flatten().any(|x|*x>=2048);self.over=!self.board.iter().flatten().any(|x|*x==0); }
}
