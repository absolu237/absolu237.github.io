type Matrix<const R: usize, const C: usize> = [[i32; C]; R];

fn transpose<const R: usize, const C: usize>(m: &Matrix<R, C>) -> Matrix<C, R> {
    let mut t = [[0; R]; C];
    for i in 0..R {
        for j in 0..C {
            t[j][i] = m[i][j];
        }
    }
    t
}

fn mul<const R: usize, const K: usize, const C: usize>(a: &Matrix<R, K>, b: &Matrix<K, C>) -> Matrix<R, C> {
    let mut out = [[0; C]; R];
    for i in 0..R {
        for j in 0..C {
            out[i][j] = (0..K).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

fn main() {
    let a: Matrix<2, 3> = [[1, 2, 3], [4, 5, 6]];
    let t = transpose(&a);
    println!("{t:?}");
    println!("{:?}", mul(&a, &t));
}
