fn by_tail(w: &[usize], a: usize, cp: usize, cf: usize) -> (usize,usize) {
    let j=(a-1).min(w.len());
    (cf*w[..j].iter().sum::<usize>()+cp*w[j..].iter().sum::<usize>(),
     (0..a.min(w.len())).map(|i| w[i..].iter().sum::<usize>()).sum())
}
fn oracle(w: &[usize], a: usize, cp: usize, cf: usize) -> (usize,usize) {
    w.iter().enumerate().fold((0,0), |(c,t),(i,&m)| {
        let life=i+1;
        (c+m*if life<a {cf} else {cp},t+m*life.min(a))
    })
}
fn main() {
    let mut cases=0;
    for code in 1..256usize {
        let w: Vec<_>=(0..4).map(|i| code/4usize.pow(i)%4).collect();
        for a in 1..=5 { for cp in 1..=3 { for cf in 4..=7 {
            assert_eq!(by_tail(&w,a,cp,cf),oracle(&w,a,cp,cf));
            cases+=1;
        }}}
    }
    let (c,t)=by_tail(&[1,2,1,2],3,2,6);
    println!("age fixtures={cases} example={c}/{t}");
}
