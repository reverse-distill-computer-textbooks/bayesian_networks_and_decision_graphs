type Table = [[i32; 2]; 2];

fn weights(p: i32, s0: i32, s1: i32) -> Table {
    [[(4-p)*(4-s0), p*(4-s1)], [(4-p)*s0, p*s1]]
}

fn optimize(w: Table, u: Table, fee: i32) -> (i32, i32) {
    let value = |y: usize, a: usize| w[y][0]*u[a][0] + w[y][1]*u[a][1];
    let baseline = (value(0,0)+value(1,0)).max(value(0,1)+value(1,1));
    let informed = value(0,0).max(value(0,1)) + value(1,0).max(value(1,1)) - 16*fee;
    (baseline, informed)
}

fn oracle(w: Table, u: Table, fee: i32, observe: bool) -> i32 {
    let mut best = i32::MIN;
    for mask in 0..if observe {4} else {2} {
        let mut score = if observe {-16*fee} else {0};
        for y in 0..2 {
            let a = (mask >> if observe {y} else {0}) & 1;
            for s in 0..2 {
                score += w[y][s]*u[a][s];
            }
        }
        best = best.max(score);
    }
    best
}

fn main() {
    let u = [[0,-8],[-3,-3]];
    if std::env::args().nth(1).as_deref() == Some("--test") {
        let mut count = 0;
        for p in 0..=4 {
            for s0 in 0..=4 {
                for s1 in 0..=4 {
                    for fee in 0..=2 {
                        let w = weights(p,s0,s1);
                        assert_eq!(optimize(w,u,fee), (oracle(w,u,fee,false),oracle(w,u,fee,true)));
                        count += 1;
                    }
                }
            }
        }
        println!("{count} exact policy comparisons passed");
    } else {
        let (a,b) = optimize(weights(2,1,3),u,0);
        println!("without report: {a}/16; with report: {b}/16");
        println!("gross value of information: {}/16",b-a);
    }
}
