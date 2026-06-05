use std::io::{Write, stdout};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};

const W: i32 = 10;
const H: i32 = 20;
const SHAPES: [u16; 7] = [
    0x00F0, // I
    0x0660, // O
    0x0270, // T
    0x0360, // S
    0x0630, // Z
    0x0170, // J
    0x0470, // L
];

#[derive(Clone, Copy)]
struct Piece {
    k: usize,
    r: u8,
    x: i32,
    y: i32,
}

struct Rng(u64);
impl Rng {
    fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        Self(seed | 1)
    }
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 32) as u32
    }
}

struct TermGuard;
impl TermGuard {
    fn enter() -> std::io::Result<Self> {
        terminal::enable_raw_mode()?;
        execute!(stdout(), EnterAlternateScreen, cursor::Hide)?;
        Ok(Self)
    }
}
impl Drop for TermGuard {
    fn drop(&mut self) {
        let _ = execute!(stdout(), cursor::Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

fn rot(mut m: u16) -> u16 {
    let mut out = 0u16;
    while m != 0 {
        let i = m.trailing_zeros() as usize;
        m &= m - 1;
        let x = i % 4;
        let y = i / 4;
        let ni = x * 4 + (3 - y);
        out |= 1 << ni;
    }
    out
}

fn cells(p: Piece) -> [(i32, i32); 4] {
    let mut m = SHAPES[p.k];
    for _ in 0..p.r {
        m = rot(m);
    }
    let mut out = [(0, 0); 4];
    let mut n = 0;
    for i in 0..16 {
        if (m >> i) & 1 == 1 {
            out[n] = (p.x + (i % 4), p.y + (i / 4));
            n += 1;
        }
    }
    out
}

fn hit(board: &[[u8; W as usize]; H as usize], p: Piece) -> bool {
    cells(p)
        .into_iter()
        .any(|(x, y)| x < 0 || x >= W || y >= H || (y >= 0 && board[y as usize][x as usize] != 0))
}

fn lock(board: &mut [[u8; W as usize]; H as usize], p: Piece) {
    for (x, y) in cells(p) {
        if y >= 0 && x >= 0 && x < W && y < H {
            board[y as usize][x as usize] = 1;
        }
    }
}

fn clear(board: &mut [[u8; W as usize]; H as usize]) -> i32 {
    let mut kept = [[0u8; W as usize]; H as usize];
    let mut dst = H as usize;
    let mut c = 0;
    for y in (0..H as usize).rev() {
        if board[y].iter().all(|&v| v != 0) {
            c += 1;
        } else {
            dst -= 1;
            kept[dst] = board[y];
        }
    }
    *board = kept;
    c
}

fn draw(
    board: &[[u8; W as usize]; H as usize],
    p: Piece,
    score: i32,
    over: bool,
) -> std::io::Result<()> {
    let pc = cells(p);
    let mut s = String::new();
    s.push_str("+----------+\r\n");
    for y in 0..H {
        s.push('|');
        for x in 0..W {
            let falling = pc.into_iter().any(|(px, py)| px == x && py == y);
            let filled = board[y as usize][x as usize] != 0;
            s.push(if falling || filled { '#' } else { ' ' });
        }
        s.push_str("|\r\n");
    }
    s.push_str("+----------+\r\n");
    s.push_str(&format!("score: {score}\r\n"));
    s.push_str(
        "a/d or <-/->: move  w or up: rotate  s or down: soft drop  space: hard drop  q: quit\r\n",
    );
    if over {
        s.push_str("GAME OVER (q to quit)\r\n");
    }
    execute!(stdout(), cursor::MoveTo(0, 0))?;
    print!("{s}");
    stdout().flush()
}

fn spawn(rng: &mut Rng) -> Piece {
    Piece {
        k: (rng.next() as usize) % SHAPES.len(),
        r: 0,
        x: 3,
        y: -1,
    }
}

fn main() -> std::io::Result<()> {
    let _term = TermGuard::enter()?;
    let mut rng = Rng::new();
    let mut board = [[0u8; W as usize]; H as usize];
    let mut piece = spawn(&mut rng);
    let mut score = 0;
    let mut over = hit(&board, piece);
    let mut last = Instant::now();

    loop {
        if event::poll(Duration::from_millis(20))?
            && let Event::Key(k) = event::read()?
        {
            if k.kind == KeyEventKind::Release {
                continue;
            }
            match k.code {
                KeyCode::Char('q') => break,
                KeyCode::Char('a') | KeyCode::Left if !over => {
                    let np = Piece {
                        x: piece.x - 1,
                        ..piece
                    };
                    if !hit(&board, np) {
                        piece = np;
                    }
                }
                KeyCode::Char('d') | KeyCode::Right if !over => {
                    let np = Piece {
                        x: piece.x + 1,
                        ..piece
                    };
                    if !hit(&board, np) {
                        piece = np;
                    }
                }
                KeyCode::Char('s') | KeyCode::Down if !over => {
                    let np = Piece {
                        y: piece.y + 1,
                        ..piece
                    };
                    if !hit(&board, np) {
                        piece = np;
                    }
                }
                KeyCode::Char('w') | KeyCode::Up if !over => {
                    let rp = Piece {
                        r: (piece.r + 1) % 4,
                        ..piece
                    };
                    let candidates = [rp, Piece { x: rp.x - 1, ..rp }, Piece { x: rp.x + 1, ..rp }];
                    if let Some(ok) = candidates.into_iter().find(|&p| !hit(&board, p)) {
                        piece = ok;
                    }
                }
                KeyCode::Char(' ') if !over => {
                    while !hit(
                        &board,
                        Piece {
                            y: piece.y + 1,
                            ..piece
                        },
                    ) {
                        piece.y += 1;
                    }
                }
                _ => {}
            }
        }

        let speed = Duration::from_millis((500i32.saturating_sub(score * 3)).max(80) as u64);
        if !over && last.elapsed() >= speed {
            last = Instant::now();
            let down = Piece {
                y: piece.y + 1,
                ..piece
            };
            if !hit(&board, down) {
                piece = down;
            } else {
                lock(&mut board, piece);
                score += clear(&mut board) * 100;
                piece = spawn(&mut rng);
                if hit(&board, piece) {
                    over = true;
                }
            }
        }

        draw(&board, piece, score, over)?;
    }

    Ok(())
}
