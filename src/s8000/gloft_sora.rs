use super::*;
use crate::rt::{self, *};

pub static INSTANCE: J<Ref<GloftSORA>> = J::new(Ref::<GloftSORA>::NULL);

pub fn init_statics() {}

#[derive(Default)]
pub struct GloftSORA {}

impl GloftSORA {
    pub fn alloc() -> Ref<GloftSORA> {
        Ref::from(GloftSORA::default())
    }
}

pub fn get_app_property(k: JStr) -> JStr {
    return if k.equals(jstr("MIDlet-Version")) { jstr("1.2.8") } else { JStr::NULL };
}
