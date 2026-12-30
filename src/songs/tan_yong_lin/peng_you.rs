use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 朋友 (Friend) - 谭咏麟 (Alan Tam)
// Source: 吉他专家 第五季 G调原版弹唱六线谱 (1=G, Capo 0, 4/4) — jita5.cc/jitapu/20600.html
// Lang: CN
// Status: playtest
// Tags: cantopop, classic, alan-tam
// Tier 2: Accurate Engraved Songbook (G-shape Capo 0 + 8-bar Intro TAB + exact barlines & pickups)
pub fn new_tab() -> Tab {
    tab! {
        "38a528a1-6ca9-4038-9fc0-798eb4921ad1"
        Meta: G Major 4 _4 84
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "Bm7" Chord ( 3: 3- 5 7- )
                "C" Chord ( 4: 3 5 )
                "D" Chord ( 5: 3 5 )
                "Dsus4" Chord ( 5: 4 5 )
                "Em" Chord ( 6: 3- 5 )
                "Am" Chord ( 2: 3- 5 )
                $duration = _1_2
                "G,G7" Chord [ ( 1: 3 5 ) ( 1: 3 5 7- ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "G" Shape ( 3 2 0 0 0 3 )
                "Bm7" Shape ( _ 0 2 0 1 0 ) +2
                "C" Shape ( _ 3 2 0 1 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                "Dsus4" Shape ( _ 5 4 0 3 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                $duration = _1_2
                "G,G7"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "G7;1" Shape ( 3 2 0 0 0 1 ) |
                $duration = _1_8
                "i:g" Pick [ 6 3 2 1@3 3 2 3 2 ] |
                "i:bm7" Pick [ 5 3 2 1 3 2 3 2 ] |
                "i:c" Pick [ 5 3 2 1 (5 4 3 2 1 **) ] |
                "i:d" Pick [ (4 3 2 1) (4 3 2 1) (4 3 2 1) (4 3 2 1) (4 3 2 1 *) (4 3 2 1) (4 3 2 1) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Intro bar 8 / Interlude bar 7 pickup -> Verse
                "v:pickup" Word [ _*** _**+ "繁"* ] |

                // Verse (18 bars; identical lyrics on pass 1 and pass 2)
                "v:1" Word [ "星"*** _** _* "流"* ] |
                "v:2" Word [ "动"*** _** _* "和"* ] |
                "v:3" Word [ "你"*** _** _* "同"* ] |
                "v:4" Word [ "路"*** _** _* "从"* ] |
                "v:5" Word [ "不"** "相"* "识"**+ "开"* "始"* ] |
                "v:6" Word [ "心"** "接"* "近"**+ "默"* "默"* ] |
                "v:7" Word [ "以"** "真"** "挚"** "待"* "人"* ] |
                "v:8" Word [ _*** _** _* "人"* ] |
                "v:9" Word [ "生"*** _** _* "如"* ] |
                "v:10" Word [ "梦"*** _** _* "朋"* ] |
                "v:11" Word [ "友"*** _** _* "如"* ] |
                "v:12" Word [ "雾"*** _** _* "难"* ] |
                "v:13" Word [ "得"** "知"* "心"**+ "几"* "经"* ] |
                "v:14" Word [ "风"** "暴"*** "为"* "着"* ] |
                "v:15" Word [ "我"** "不"** "退"** "半"* "步"* ] |
                "v:16" Word [ _*** _* "正"* "是"** ] |
                "v:17" Word [ "你"*** _*** ] |
                "v:18" Word [ _** "遥"* "遥"* "晚"** "空"** ] |

                // Chorus (19 bars + bar 20 ending)
                "c:1" Word [ "点"* "点"* "星"* "光"* "息"* "息"* "相"* "关"* ] |
                "c:2" Word [ "你"* "我"* "那"* "怕"* "荆"* "棘"* "铺"** ] |
                "c:3" Word [ "满"*** _** _* "路"* ] |
                "c:4" Word [ _*** _*** ] |
                "c:5" Word [ "替"* "我"* "解"* "开"* "心"* "中"* "的"* "孤"* ] |
                "c:6" Word [ "单"*** _** "是" "谁" "明"* ] |
                "c:7" Word [ "白"**+ "我"**+ _** ] |
                "c:8" Word [ _** "情"* "同"* "两"** "手"** ] |
                "c:9" Word [ "一"* "起"* "开"* "心"* "一"* "起"* "悲"* "伤"* ] |
                "c:10" Word [ "彼"* "此"* "分"* "担"* "总"* "不"* "分"* "我"* ] |
                "c:11" Word [ _*** _** "或"* "你"* ] |
                "c:12" Word [ _*** _*** ] |
                "c:13" Word [ "你"* "为"* "了"* "我"*** _* ] |
                "c:14" Word [ "我"* "为"* "了"* "你"*** _* ] |
                "c:15" Word [ _** "共"* "赴"* "患"* "难"* "绝"* "望"* ] |
                "c:16" Word [ "里"*** _** "紧" "握" "你"* ] |
                "c:17" Word [ "手"*** _*** ] |
                "c:18" Word [ _*** "朋"** "友"** ] |
                "c:19" Word [ _*** _*** ] |
                "c2:20" Word [ _** "遥"* "遥"* "晚"** "空"** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:g" | ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ; "i:bm7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:c" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "i:d" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:g" | ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ; "i:bm7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:c" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "i:d" | ]
                    lyrics [ "v:pickup" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:3" | ]
                } {
                    chord [ "Dsus4" 1 ]
                    guitar [ "Dsus4" 1 ]
                    lyrics [ "v:4" | ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ]
                    lyrics [ "v:5" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v:6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:7" | ]
                } {
                    chord [ "Dsus4" 1 ]
                    guitar [ "Dsus4" 1 ]
                    lyrics [ "v:8" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:9" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v:10" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:11" | ]
                } {
                    chord [ "Dsus4" 1 ]
                    guitar [ "Dsus4" 1 ]
                    lyrics [ "v:12" | ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ]
                    lyrics [ "v:13" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v:14" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:15" | ]
                } {
                    chord [ "Dsus4" 1 ]
                    guitar [ "Dsus4" 1 ]
                    lyrics [ "v:16" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:17" | ]
                } {
                    chord [ "G,G7" | ]
                    guitar [ "G,G7" | ]
                    lyrics [ "v:18" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:13" | ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ]
                    lyrics [ "c:14" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:16" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:17" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:18" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:19" | ]
                } {
                    chord [ "G" 1 @ 2 ]
                    guitar [ "G" 1 @ 2 ]
                    lyrics [ "c2:20" | @ 2 ]
                }
            ]}
            {interlude Interlude [
                {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ; "i:bm7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:c" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "i:d" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:g" | ]
                } {
                    chord [ "Bm7" 1 ]
                    guitar [ "Bm7" 1 ; "i:bm7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:c" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "i:d" | ]
                    lyrics [ "v:pickup" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                }
            ]}
        ]
        Form: intro verse chorus interlude verse chorus chorus outro
    }
}
