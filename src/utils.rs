#[macro_export]
macro_rules! gtk_get {
    ($builder:expr, $id:ident : $ty:ty) => {
        $builder
            .object::<$ty>(stringify!($id))
            .expect(concat!("GTK widget not found: ", stringify!($id)))
    };
}
