//! Bilingual (zh-CN / en) copy and NPC portrait dialogue lines.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    pub fn detect(saved: &str) -> Self {
        match saved {
            "zh" => Lang::Zh,
            "en" => Lang::En,
            _ => {
                if std::env::var("GIZLET_LANG").is_ok_and(|v| v.to_lowercase().starts_with("en")) {
                    Lang::En
                } else {
                    Lang::Zh
                }
            }
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Zh => "zh",
            Lang::En => "en",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Lang::Zh => Lang::En,
            Lang::En => Lang::Zh,
        }
    }

    pub fn pick<'a>(self, zh: &'a str, en: &'a str) -> &'a str {
        match self {
            Lang::Zh => zh,
            Lang::En => en,
        }
    }
}

pub fn npc_line(key: &str, lang: Lang) -> (&'static str, &'static str) {
    match key {
        "l1_keeper" => (
            lang.pick("面具叔", "KEEPER"),
            lang.pick(
                "信号塔快断电啦！按 A 跳跃，顺路收齐 3 枚徽章冲向终点旗！",
                "Relay tower is fading! Press A to jump and grab all 3 badges!",
            ),
        ),
        "l3_bit" => (
            lang.pick("机灵豆", "BIT"),
            lang.pick(
                "按 B 空中冲刺能撞破脆砖墙！撞到紫色晶核还能立刻再冲一次！",
                "Press B to air-dash through crumbly walls! Purple crystals refresh dash!",
            ),
        ),
        "l4_keeper" => (
            lang.pick("面具叔", "KEEPER"),
            lang.pick(
                "顺着发光虚线走！踩下高台开关，远处的红色机关大门就会弹开！",
                "Follow the glowing wire! Step on the high switch to open the red gate!",
            ),
        ),
        "l4_gate_open" => (
            lang.pick("面具叔", "KEEPER"),
            lang.pick(
                "漂亮！信号电路通了，乘移动平台冲向大门吧！",
                "Nice! Signal wired—ride the moving platform straight through!",
            ),
        ),
        "l6_bit" => (
            lang.pick("机灵豆", "BIT"),
            lang.pick(
                "就差最后一步！冲过终点旗，看看能不能刷新标准时间三星纪录！",
                "Final stretch! Dash to the goal flag and beat the par-time 3-star record!",
            ),
        ),
        "hop_start" => (
            lang.pick("跳跳", "HOP"),
            lang.pick(
                "出发！6 座信号浮岛，全速接力！",
                "Let's roll! Full-speed relay across the sky islands!",
            ),
        ),
        "hop_bonk" => (
            lang.pick("跳跳", "HOP"),
            lang.pick(
                "哎哟扎脚啦！立刻从检查点再冲一次！",
                "Ouch! Back at the checkpoint—let's nail it this time!",
            ),
        ),
        "hop_clear_3" => (
            lang.pick("跳跳", "HOP"),
            lang.pick(
                "三星到手！全徽章加上速通达标，信号满格！",
                "3 Stars! All badges + par time cleared—full signal!",
            ),
        ),
        "hop_clear" => (
            lang.pick("跳跳", "HOP"),
            lang.pick(
                "信号接通！再冲一把把徽章和速通星也拿下吧！",
                "Relay lit! Replay for all 3 badges and the par-time star!",
            ),
        ),
        _ => (
            lang.pick("跳跳", "HOP"),
            lang.pick("向终点冲刺！", "Dash for the goal!"),
        ),
    }
}
