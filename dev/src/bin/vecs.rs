fn main() {
    // set_len, as_mut_ptr
    let size = 4_usize;
    let mut v: Vec<i32> = Vec::with_capacity(size);
    let v_ptr = v.as_mut_ptr();
    unsafe {
        for i in 0..size {
            *v_ptr.add(i) = i as i32;
        }
        v.set_len(size);
    }
    println!("{:?}", v);

    // mutating loop over a Vec vs. retain
    let mut vec_even: Vec<i32> = Vec::new();
    for ptr in v.iter_mut() {
        if *ptr % 2 == 0 {
            vec_even.push(*ptr);
        }
    }
    println!("{vec_even:?}");

    let mut iter = [true, false].iter().cycle();
    v.retain(|_| *iter.next().unwrap());
    println!("{v:?}");

    // leak
    let mut v = vec![1, 2, 3, 4];
    v.shrink_to_fit();
    let leaked = v.leak();
    let length = leaked.len();
    let ptr = leaked.as_mut_ptr();
    let v = unsafe { Vec::from_raw_parts(ptr, length, length) };
    println!("from raw parts: {v:?}");

    // reserve
    let mut v = Vec::<i32>::new();
    v.reserve(10);
    assert!(v.capacity() >= 10);
}