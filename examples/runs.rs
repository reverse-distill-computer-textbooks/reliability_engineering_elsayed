fn count(weights: &[usize], k: usize) -> usize {
    let mut s = vec![0; k];
    s[0] = 1;
    for &w in weights {
        let reset = (3-w)*s.iter().sum::<usize>();
        for j in (1..k).rev() { s[j] = w*s[j-1]; }
        s[0] = reset;
    }
    s.iter().sum()
}
fn oracle(w: &[usize], k: usize) -> usize {
    (0..3usize.pow(w.len() as u32)).filter(|&t| {
        let bits: Vec<_> = w.iter().enumerate().map(|(i,&v)| t/3usize.pow(i as u32)%3 < v).collect();
        !bits.windows(k).any(|r| r.iter().all(|&b| b))
    }).count()
}
fn main() {
    let mut cases = 0;
    for n in 1..=5 {
        for t in 0..4usize.pow(n) {
            let w: Vec<_> = (0..n).map(|i| t/4usize.pow(i)%4).collect();
            for k in 1..=n as usize+1 {
                assert_eq!(count(&w,k),oracle(&w,k)); cases += 1;
            }
        }
    }
    println!("run fixtures={cases} example={}/27",count(&[1,2,1],2));
}
