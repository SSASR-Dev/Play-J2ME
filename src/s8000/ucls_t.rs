use super::*;
use crate::rt::{self, *};

pub static u_i_a: J<i32> = J::new(0);
pub static u_i_b: J<i32> = J::new(0);
pub static u_i_c: J<i32> = J::new(0);
pub static u_i_d: J<i32> = J::new(0);
pub static u_image_a: J<Image> = J::new(Image::NULL);
pub static u_graphics_a: J<Graphics> = J::new(Graphics::NULL);

pub fn init_statics() {
    u_i_a.set(hd::WIDTH.get());
    u_i_b.set(hd::HEIGHT.get());
    u_i_c.set(u_i_a.get());
    u_i_d.set(u_i_b.get());
    u_graphics_a.set(u_image_a.assign(rt::image_create_image_2(u_i_c.get(), u_i_d.get())).get_graphics());
}

pub fn resize() {
    u_i_a.set(hd::WIDTH.get());
    u_i_b.set(hd::HEIGHT.get());
    u_i_c.set(u_i_a.get());
    u_i_d.set(u_i_b.get());
    u_image_a.set(rt::image_create_image_2(u_i_c.get(), u_i_d.get()));
    u_graphics_a.set(u_image_a.get().get_graphics());
}

pub fn um_a_168(g: Graphics, image: Image) {
    g.draw_region(image.clone(), 0, 0, u_i_c.get(), u_i_d.get(), 0, 0, 0, 20);
}
