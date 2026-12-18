use crate::*;
impl World {
    /// Validate identities and authored constraints before issuing the first turn.
    pub fn validate(&self) -> Result<(), String> {
        if !(1..=26).contains(&self.grid.0)
            || !(1..=64).contains(&self.grid.1)
            || self.walls.is_empty()
            || self.walls.len() % self.grid.area() != 0
            || self.walls.len() / self.grid.area() > 64
            || self.capacity < 1
            || self.specs.len() > 1024
        {
            return Err("地图尺寸、对象数或负重无效".into());
        }
        for x in &self.specs {
            if x.name.is_empty()
                || [x.mass, x.price, x.coins, x.brittle, x.damage, x.pressure]
                    .into_iter()
                    .any(|n| !(0..=10000).contains(&n))
                || (x.portable && x.mass == 0)
                || (x.price > 0 && x.coins > 0)
                || (x.pressure > 0 && x.channel == 0)
                || x.exit.is_some_and(|i| self.walls.get(i) != Some(&false))
            {
                return Err(format!("物件参数异常：{}", x.name));
            }
        }
        for k in &self.signals {
            if k.channel == 0
                || !self
                    .specs
                    .iter()
                    .any(|x| x.channel == k.channel && x.pressure == 0)
            {
                return Err("信号没有接收者".into());
            }
            k.when.validate(self)?
        }
        self.check(&self.start)
    }
    pub fn check(&self, s: &State) -> Result<(), String> {
        if self.specs.len() != s.bodies.len()
            || s.bodies.get(self.player).and_then(Body::at).is_none()
        {
            return Err("对象身份或行动者丢失".into());
        }
        if s.hp < 1 || s.gold < 0 || self.load(s, self.player) > self.capacity {
            return Err("生命、钱或负重越界".into());
        }
        for (i, b) in s.bodies.iter().enumerate() {
            let x = &self.specs[i];
            match b.place {
                Place::Tile(a) => {
                    if self.walls.get(a) != Some(&false) {
                        return Err(format!("{} 在地图外或墙内", x.name));
                    }
                    if self.solid(s, i)
                        && s.bodies[..i]
                            .iter()
                            .enumerate()
                            .any(|(j, p)| p.at() == Some(a) && self.solid(s, j))
                    {
                        return Err("实体重叠".into());
                    }
                }
                Place::Held(owner) => {
                    if owner != self.player || !(x.portable || b.down) {
                        return Err("非法持有".into());
                    }
                }
                Place::Gone => {
                    if !(x.fragile || x.coins > 0) {
                        return Err(format!("{} 无故消失", x.name));
                    }
                }
            }
            if b.down && (b.target.is_some() || x.damage == 0) {
                return Err("倒地者仍能行动或身份错误".into());
            }
        }
        Ok(())
    }
}
