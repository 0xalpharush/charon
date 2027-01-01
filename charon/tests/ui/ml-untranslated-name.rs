//@ no-default-options
//@ charon-args=--exclude=crate::Hidden
#![feature(register_tool)]
#![register_tool(pattern)]
struct Hidden;
struct Tag<T>(T);
impl Tag<Hidden> {
    #[pattern::pass("test_crate::{test_crate::Tag<test_crate::Hidden>}::answer")]
    #[pattern::fail("test_crate::{test_crate::Tag<test_crate::Tag>}::answer")]
    fn answer() -> u32 { 42 }
}
