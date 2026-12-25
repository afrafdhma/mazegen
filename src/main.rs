use std::collections::{HashMap, VecDeque};
use std::env;

/// PRNG sederhana LCG 64-bit agar hasil deterministik berdasarkan seed.
struct Rng(u64);
impl Rng {
    fn next_usize(&mut self, bound: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 32) as usize) % bound
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Dfs,
    BinaryTree,
}

#[derive(Debug, Clone)]
pub struct Maze {
    pub w: usize,
    pub h: usize,
    pub grid: Vec<Vec<char>>, // '#' dinding, ' ' jalan, '.' solusi
}

impl Maze {
    pub fn generate(cells_w: usize, cells_h: usize, algo: Algorithm, seed: u64) -> Self {
        let cw = cells_w.max(2);
        let ch = cells_h.max(2);
        let w = cw * 2 + 1;
        let h = ch * 2 + 1;
        let mut grid = vec![vec!['#'; w]; h];
        let mut rng = Rng(seed);

        match algo {
            Algorithm::Dfs => {
                let mut visited = vec![vec![false; cw]; ch];
                let mut stack = vec![(0usize, 0usize)];
                visited[0][0] = true;
                grid[1][1] = ' ';
                let dirs = [(0isize, -1isize), (1, 0), (0, 1), (-1, 0)];
                while let Some(&(cx, cy)) = stack.last() {
                    let mut nbrs = Vec::new();
                    for (dx, dy) in dirs {
                        let nx = cx as isize + dx;
                        let ny = cy as isize + dy;
                        if nx >= 0 && ny >= 0 && (nx as usize) < cw && (ny as usize) < ch {
                            if !visited[ny as usize][nx as usize] {
                                nbrs.push((nx as usize, ny as usize));
                            }
                        }
                    }
                    if nbrs.is_empty() {
                        stack.pop();
                    } else {
                        let (nx, ny) = nbrs[rng.next_usize(nbrs.len())];
                        visited[ny][nx] = true;
                        grid[ny * 2 + 1][nx * 2 + 1] = ' ';
                        grid[cy + ny + 1][cx + nx + 1] = ' ';
                        stack.push((nx, ny));
                    }
                }
            }
            Algorithm::BinaryTree => {
                for cy in 0..ch {
                    for cx in 0..cw {
                        grid[cy * 2 + 1][cx * 2 + 1] = ' ';
                        let can_north = cy > 0;
                        let can_west = cx > 0;
                        if can_north && can_west {
                            if rng.next_usize(2) == 0 {
                                grid[cy * 2][cx * 2 + 1] = ' ';
                            } else {
                                grid[cy * 2 + 1][cx * 2] = ' ';
                            }
                        } else if can_north {
                            grid[cy * 2][cx * 2 + 1] = ' ';
                        } else if can_west {
                            grid[cy * 2 + 1][cx * 2] = ' ';
                        }
                    }
                }
            }
        }
        Self { w, h, grid }
    }

    /// Memecahkan labirin dari kiri-atas (1,1) ke kanan-bawah (w-2,h-2) menggunakan BFS.
    pub fn solve(&mut self) -> Option<usize> {
        let start = (1usize, 1usize);
        let goal = (self.w - 2, self.h - 2);
        let mut q = VecDeque::new();
        let mut parent: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
        q.push_back(start);
        parent.insert(start, start);

        while let Some((x, y)) = q.pop_front() {
            if (x, y) == goal {
                let mut cur = goal;
                let mut steps = 0;
                loop {
                    self.grid[cur.1][cur.0] = '.';
                    steps += 1;
                    if cur == start {
                        break;
                    }
                    cur = parent[&cur];
                }
                self.grid[start.1][start.0] = 'S';
                self.grid[goal.1][goal.0] = 'E';
                return Some(steps);
            }
            for (dx, dy) in [(0isize, -1isize), (1, 0), (0, 1), (-1, 0)] {
                let nx = x as isize + dx;
                let ny = y as isize + dy;
                if nx >= 0 && ny >= 0 && (nx as usize) < self.w && (ny as usize) < self.h {
                    let np = (nx as usize, ny as usize);
                    if self.grid[np.1][np.0] != '#' && !parent.contains_key(&np) {
                        parent.insert(np, (x, y));
                        q.push_back(np);
                    }
                }
            }
        }
        None
    }

    pub fn render_ascii(&self) -> String {
        self.grid
            .iter()
            .map(|row| row.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let w: usize = args.get(0).and_then(|s| s.parse().ok()).unwrap_or(10);
    let h: usize = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(6);
    let algo = match args.get(2).map(|s| s.as_str()) {
        Some("bintree") => Algorithm::BinaryTree,
        _ => Algorithm::Dfs,
    };
    let seed: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(42);

    let mut maze = Maze::generate(w, h, algo, seed);
    let steps = maze.solve().unwrap_or(0);
    println!("{}", maze.render_ascii());
    println!("\nPanjang jalur solusi (BFS): {} langkah", steps);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dfs_maze_deterministic_and_solvable() {
        let mut m1 = Maze::generate(6, 5, Algorithm::Dfs, 123);
        let mut m2 = Maze::generate(6, 5, Algorithm::Dfs, 123);
        assert_eq!(m1.render_ascii(), m2.render_ascii());
        assert!(m1.solve().is_some());
        assert!(m2.solve().is_some());
        assert!(m1.render_ascii().contains('S') && m1.render_ascii().contains('E'));
    }

    #[test]
    fn bintree_maze_solvable() {
        let mut m = Maze::generate(5, 5, Algorithm::BinaryTree, 99);
        assert!(m.solve().is_some());
    }
}
