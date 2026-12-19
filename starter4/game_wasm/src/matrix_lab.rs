pub const EPS: f64 = 1e-6;

#[derive(Clone, Debug, PartialEq)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<f64>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum NonHomogenSolution {
    Unique(Vec<f64>),
    Infinite,
    Inconsistent,
}
#[derive(Clone, Debug, PartialEq)]
pub enum HomogenSolution {
    TrivialOnly,
    NonTrivial(Vec<f64>),
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Self {
        assert_eq!(rows.checked_mul(cols), Some(data.len()));
        Self { rows, cols, data }
    }
    pub fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col]
    }
    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.rows && col < self.cols);
        self.data[row * self.cols + col] = value;
    }
    pub fn multiply(&self, rhs: &Matrix) -> Option<Matrix> {
        if self.cols != rhs.rows {
            return None;
        }
        let mut data = vec![0.0; self.rows * rhs.cols];
        for i in 0..self.rows {
            for j in 0..rhs.cols {
                let mut sum = 0.0;
                for k in 0..self.cols {
                    sum += self.get(i, k) * rhs.get(k, j);
                }
                data[i * rhs.cols + j] = sum;
            }
        }
        Some(Matrix::new(self.rows, rhs.cols, data))
    }

    pub fn transpose(&self) -> Matrix {
        let mut data = vec![0.0; self.rows * self.cols];
        for i in 0..self.rows {
            for j in 0..self.cols {
                data[j * self.rows + i] = self.get(i, j);
            }
        }
        Matrix::new(self.cols, self.rows, data)
    }

    pub fn det_obe(&self) -> Option<f64> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        if n == 0 {
            return Some(1.0);
        }
        let mut m: Vec<Vec<f64>> = (0..n)
            .map(|r| self.data[r * n..(r + 1) * n].to_vec())
            .collect();
        let mut det = 1.0;

        for col in 0..n {
            let mut pivot = col;
            for r in (col + 1)..n {
                if m[r][col].abs() > m[pivot][col].abs() {
                    pivot = r;
                }
            }
            if m[pivot][col].abs() <= EPS {
                return Some(0.0);
            }
            if pivot != col {
                m.swap(col, pivot);
                det = -det;
            }
            let pivot_val = m[col][col];
            det *= pivot_val;

            for r in (col + 1)..n {
                let factor = m[r][col] / pivot_val;
                for c in col..n {
                    m[r][c] -= factor * m[col][c];
                }
            }
        }
        Some(det)
    }

    pub fn inverse_gauss_jordan(&self) -> Option<Matrix> {
        if self.rows != self.cols {
            return None;
        }
        let n = self.rows;
        let mut aug = vec![vec![0.0; 2 * n]; n];
        for i in 0..n {
            for j in 0..n {
                aug[i][j] = self.get(i, j);
            }
            aug[i][n + i] = 1.0;
        }

        for col in 0..n {
            let mut pivot = col;
            for r in (col + 1)..n {
                if aug[r][col].abs() > aug[pivot][col].abs() {
                    pivot = r;
                }
            }
            if aug[pivot][col].abs() <= EPS {
                return None;
            }
            if pivot != col {
                aug.swap(col, pivot);
            }
            let pivot_val = aug[col][col];
            for c in 0..(2 * n) {
                aug[col][c] /= pivot_val;
            }
            for r in 0..n {
                if r != col {
                    let factor = aug[r][col];
                    for c in 0..(2 * n) {
                        aug[r][c] -= factor * aug[col][c];
                    }
                }
            }
        }

        let mut data = Vec::with_capacity(n * n);
        for i in 0..n {
            data.extend_from_slice(&aug[i][n..2 * n]);
        }
        Some(Matrix::new(n, n, data))
    }
    pub fn rank_and_nullity(&self) -> (usize, usize) {
        let mut m: Vec<Vec<f64>> = (0..self.rows)
            .map(|r| self.data[r * self.cols..(r + 1) * self.cols].to_vec())
            .collect();
        let rank = rref(&mut m, self.cols).len();
        let nullity = self.cols - rank;
        (rank, nullity)
    }
}

fn rref(matrix: &mut [Vec<f64>], num_vars: usize) -> Vec<usize> {
    let rows = matrix.len();
    if rows == 0 {
        return Vec::new();
    }
    let cols = matrix[0].len();
    let mut pivot_cols = Vec::new();
    let mut pivot_row = 0;

    for col in 0..num_vars.min(cols) {
        if pivot_row >= rows {
            break;
        }
        let mut best = pivot_row;
        for r in (pivot_row + 1)..rows {
            if matrix[r][col].abs() > matrix[best][col].abs() {
                best = r;
            }
        }
        if matrix[best][col].abs() <= EPS {
            continue;
        }
        matrix.swap(pivot_row, best);
        let pivot_val = matrix[pivot_row][col];
        for c in col..cols {
            matrix[pivot_row][c] /= pivot_val;
        }
        for r in 0..rows {
            if r != pivot_row {
                let factor = matrix[r][col];
                if factor.abs() > 0.0 {
                    for c in col..cols {
                        matrix[r][c] -= factor * matrix[pivot_row][c];
                    }
                }
            }
        }
        pivot_cols.push(col);
        pivot_row += 1;
    }

    pivot_cols
}

pub fn solve_spl_non_homogen(a: &Matrix, b: &[f64]) -> NonHomogenSolution {
    assert_eq!(a.rows, b.len());
    let mut aug: Vec<Vec<f64>> = (0..a.rows)
        .map(|r| {
            let mut row = Vec::with_capacity(a.cols + 1);
            row.extend_from_slice(&a.data[r * a.cols..(r + 1) * a.cols]);
            row.push(b[r]);
            row
        })
        .collect();

    let pivot_cols = rref(&mut aug, a.cols);
    let rank = pivot_cols.len();

    for row in aug.iter().skip(rank) {
        if row[a.cols].abs() > EPS {
            return NonHomogenSolution::Inconsistent;
        }
    }

    if rank < a.cols {
        return NonHomogenSolution::Infinite;
    }

    let x = (0..a.cols).map(|i| aug[i][a.cols]).collect();
    NonHomogenSolution::Unique(x)
}

pub fn solve_spl_homogen(a: &Matrix) -> HomogenSolution {
    let mut m: Vec<Vec<f64>> = (0..a.rows)
        .map(|r| a.data[r * a.cols..(r + 1) * a.cols].to_vec())
        .collect();
    let pivot_cols = rref(&mut m, a.cols);

    if pivot_cols.len() == a.cols {
        return HomogenSolution::TrivialOnly;
    }

    let mut is_pivot = vec![false; a.cols];
    for &c in &pivot_cols {
        is_pivot[c] = true;
    }
    let free_col = (0..a.cols).find(|&c| !is_pivot[c]).unwrap();

    let mut v = vec![0.0; a.cols];
    v[free_col] = 1.0;
    for (r, &p) in pivot_cols.iter().enumerate() {
        v[p] = -m[r][free_col];
    }
    HomogenSolution::NonTrivial(v)
}

pub fn cross_product_3d(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]                                                                                                                   
mod tests;