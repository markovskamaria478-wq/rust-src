struct A {
    a: u32,
    b: bool,
    c: char,
}
struct ARepr {
    a: u32,
    b: bool,
    c: char,
    _pad: [u8; 3],
}

enum Foo {
    Empty,
    Number(i32),
    Vec(Vec<String>),
}

struct FooRepr {
    vec: [usize; 3],
}

struct B {
    a: u8,
    b: u16,
    c: u8,
}
struct F {
    name: String,
    id: u8,
}
struct G {
    a: u8,
    b: u16,
    c: u8,
    d: u64,
    e: u8,
}

enum M2 {
    A,
    B(u32),
}

struct M2Repr {
    tag: u8,
    _pad: [u8; 3],
    data: u32,
}

enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Point,
}

struct ShapeRepr {
    tag: u8,
    _pad: [u8; 7],
    data: (f64, f64),
}

fn main() {
    // scalar types
    assert_eq!(size_of::<i32>(), 4);
    assert_eq!(size_of::<i128>(), 16);
    assert_eq!(size_of::<bool>(), 1);

    // compound types
    assert_eq!(size_of::<(i32, u8, char)>(), 12); // tail padding equals to 3
    assert_eq!(size_of::<[u32; 4]>(), 16);

    assert_eq!(size_of::<&i32>(), 8); // 8 bytes on my 64-bit machine
    assert_eq!(size_of::<String>(), 24); // three multiplied by 8 bytes
    assert_eq!(size_of::<&str>(), 16); // fat pointer

    assert_eq!(size_of::<Option<i32>>(), 8);
    assert_eq!(align_of::<Option<i32>>(), 4);

    assert_eq!(size_of::<A>(), 12);
    assert_eq!(size_of::<ARepr>(), 12);

    assert_eq!(size_of::<Foo>(), 24);
    assert_eq!(size_of::<FooRepr>(), 24);

    assert_eq!(size_of::<B>(), 4);
    assert_eq!(size_of::<F>(), 32);
    assert_eq!(size_of::<G>(), 16);
    assert_eq!(size_of::<M2>(), 8);
    assert_eq!(size_of::<M2Repr>(), 8);
    assert_eq!(size_of::<(f64, f64)>(), 16);
    assert_eq!(size_of::<Shape>(), 24);
    assert_eq!(size_of::<ShapeRepr>(), 24);

    assert_eq!(size_of::<(u8, u32, u8)>(), 8);
    assert_eq!(align_of::<(u8, u32, u8)>(), 4);

    assert_eq!(size_of::<(f64, u8, f32)>(), 16);
    assert_eq!(align_of::<(f64, u8, f32)>(), 8);

    assert_eq!(size_of::<[(u8, u32); 3]>(), 24);

    assert_eq!(size_of::<&str>(), 16);
    assert_eq!(size_of::<&[i32; 4]>(), 8);

    assert_eq!(size_of::<Option<u8>>(), 2); // tag + data
    assert_eq!(size_of::<Option<&u8>>(), 8);
    assert!(size_of::<Option<&i32>>() == size_of::<&i32>());
}
