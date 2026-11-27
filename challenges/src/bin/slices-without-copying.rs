fn b6_str(text: &str, c: char) -> Option<&str> {
    for (index, char) in text.char_indices() {
        if c == char {
            return Some(&text[index..]);
        }
    }
    None
}

fn b6_arr(view: &[i32], num: i32) -> Option<&[i32]> {
    for (byte, n) in view.iter().enumerate() {
        if *n == num {
            return Some(&view[byte..]);
        }
    }
    None
}

fn main() {
    let mut s = String::from("héllo");
    if let Some(s_slice) = b6_str(&s, 'z') {
        // s.clear();
        // error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
        println!("{s_slice}");
    } else {
        println!("The character wasn't found.");
    }

    let mut a = [1, 4, 6, 7, 9, 10];
    if let Some(view) = b6_arr(&a, 11) {
        // a[0] = 100;
        // error[E0506]: cannot assign to `a[_]` because it is borrowed
        println!("{view:?}");
    } else {
        println!("The number wasn't found.");
    }

    // Variables `s` and `a` can only be mutated after the slice's last use.
    // A slice is a view into the original's memory, so changing the original while the view is in use could
    // leave the view showing data that no longer exists, and the compiler rejects that at compile time.
}