use bytemuck::must_cast_mut;

pub fn cast(i: &mut i32) -> &mut [u8; 32] {
	must_cast_mut(i)
}
