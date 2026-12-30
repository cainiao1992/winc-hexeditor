mod font;
mod inspect;
mod model;
mod protocol;
mod render;

use winc_plugin::Messages;

fn messages() -> Messages {
    let en = include_str!("../plugins/hexeditor/locales/en-US.json");
    let zh = include_str!("../plugins/hexeditor/locales/zh-CN.json");
    Messages::new(&[("en-US", en), ("zh-CN", zh)], protocol::fault_key)
}

fn main() {
    winc_plugin::serve(messages(), protocol::Plugin::default());
}
