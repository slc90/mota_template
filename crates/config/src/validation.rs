use std::io;

/// 两个程序都支持 100%、125%、150% 和 200% 缩放。
pub fn validate_scale_factor(scale: f32) -> io::Result<()> {
    if ![1.0, 1.25, 1.5, 2.0].contains(&scale) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "scale_factor 必须为 1.0、1.25、1.5 或 2.0",
        ));
    }
    Ok(())
}

/// 主世界和渲染世界分别使用一个有效且互不相同的 BRP 端口。
pub fn validate_brp_ports(main: u16, render: u16) -> io::Result<()> {
    for (name, port) in [("brp_port", main), ("brp_render_port", render)] {
        if !(1024..=65534).contains(&port) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{name} 必须为 1024 到 65534"),
            ));
        }
    }
    if main == render {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "brp_port 和 brp_render_port 不能相同",
        ));
    }
    Ok(())
}
