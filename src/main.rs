#![macro_use]
use nalgebra::{matrix, vector, LU};

fn main() {
    let a = matrix![
        1.0,0.0,3.0;
        1.0,2.0,3.0;
        0.0,2.0,5.0;
    ];

    let b = vector![1.0, 2.0, 3.0];

    let chol = a.clone().cholesky().unwrap();
    let ans = chol.l();

    println!("ans = {:#?}", ans);

    println!("A = {:?}", a);

    let c = a.map(|x: f64| x.sin());

    let ans = LU::new(a).solve(&b);
    println!("ans = {:?}", &ans);
    let ans = LU::new(c).solve(&b);
    println!("ans = {:?}", &ans);

    let c = vector![1.0];
    println!("&c = {:#?}", &c);
}
