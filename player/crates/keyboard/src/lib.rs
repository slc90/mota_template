//! Player 的键盘绑定和操作消息分发。

mod keyboard;

pub use keyboard::{
    AfterInput, HandleInput, KeyChange, KeyboardPlugin, MenuAction, ReadKeyboard, change_key,
};
