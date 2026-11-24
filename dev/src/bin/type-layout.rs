struct A {
    a: u8,
    b: u32, // align is 4
    c: u16,
    _pad2: u8,
}

struct Foo<u16, u32> {
    count: u16,
    data1: u16,
    data2: u32,
}

struct Bar<u32, u16> {
    count: u16,
    _pad1: [u8; 2],
    data1: u32,
    data2: u16,
    _pad2: [u8; 2],
}

enum Data {
    A(u32),
    B(u64),
    C(u8),
}

struct DataRepr {
    data: u64,
    _pad: [u8; 7],
    tag: u8,
}

fn main() {
    assert_eq!(size_of::<i128>(), 16);
    assert_eq!(align_of::<i128>(), 16);

    assert_eq!(align_of::<i64>(), 8);

    // All pointers to DSTs are currently twice the size of the size of usize
    // and have the same alignment
    assert_eq!(size_of::<&str>(), 16);
    assert_eq!(align_of::<&str>(), 8);

    assert_eq!(size_of::<[i32; 3]>(), 12);
    assert_eq!(size_of::<&[i32]>(), 16); // fat pointer
    assert_eq!(align_of::<&[i32]>(), 8);

    assert_eq!(size_of::<()>(), 0); // unit tuple is a zero-sized type
    assert_eq!(align_of::<()>(), 1); // unit tuple's align is a power of 2

    assert_eq!(size_of::<A>(), 8); // the overall type's size is a multiple of its alignment
    assert_eq!(size_of::<Bar<u32, u16>>(), 12);
    assert_eq!(size_of::<Data>(), 16);
    assert_eq!(size_of::<DataRepr>(), 16);
    assert_eq!(align_of::<Data>(), 8);
    assert_eq!(align_of::<DataRepr>(), 8);

    // The field needs at least as many impossible values as there are other variants to mark.
    assert_eq!(size_of::<Option<i32>>(), 8);
    assert_eq!(size_of::<Option<&i32>>(), 8); // the reference is the size of an address; the compiler stores None as the null address
}