use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 好久不见 (Long Time No See) - 陈奕迅 (Eason Chen)
// Source: 朱磊制谱 中级弹唱吉他谱 (1=C, Capo 0, 4/4) — haijt.com/pu/look/834
// Lang: CN
// Status: playtest
// Tags: mandopop, ballad, eason
// Tier 2: Accurate Engraved Songbook (C-shape Capo 0 + Intro TAB + exact bar pickups)
pub fn new_tab() -> Tab {
    tab! {
        "7c4f9b12-8a31-4d6e-9c24-5e1a8f0b3d71"
        Meta: C Major 4 _4 68
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "Em" Chord ( 3: 3- 5 )
                "Am" Chord ( 6: 3- 5 )
                "F" Chord ( 4: 3 5 )
                "G" Chord ( 5: 3 5 )
                "Dm" Chord ( 2: 3- 5 )
                $duration = _1_2
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "C,G" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "Em,Am" Chord [ ( 3: 3- 5 ) ( 6: 3- 5 ) ] |
                "G,F" Chord [ ( 5: 3 5 ) ( 4: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "G" Shape ( 3 2 0 0 0 3 )
                "Dm" Shape ( _ _ 0 2 3 1 )
                $duration = _1_2
                "F,G"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "C,G"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "Em,Am"
                    "Em;1" Shape ( 0 2 2 0 0 0 )
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                "G,F"
                    "G;3" Shape ( 3 2 0 0 0 3 )
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1 |
                $duration = _1_8
                "i:1" Pick [ 5 4 3 2@0 2 1@3 2@3 2@0 ] |
                "i:2" Pick [ 5 4 3 2 2@1 1@3 2@3 2@1 ] |
                "i:3" Pick [ 5 4 3 4 2@1 1@3 2@3 2@1 ] |
                "i:4" Pick [ 6 4 3 2@1 2@0* _* ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Verse 1 (exact barlines & pickups from engraved C-shape Capo 0 sheet)
                "v1:1" Word [ "我"** "来"* "到"* _*** ] |
                "v1:2" Word [ "你"* "的"* "城"** "市"*** ] |
                "v1:3" Word [ _* "走"* "过"* "你"* "来"* "时"** "的"* ] |
                "v1:4" Word [ "路"*** _*** ] |
                "v1:5" Word [ "想"** "像"* "着"* "没"*** ] |
                "v1:6" Word [ "我"* "的"* "日"* "子"*** "你" "是" ] |
                "v1:7" Word [ "怎"** "样"** "的"** "孤"* "独"* ] |
                "v1:8" Word [ _*** _*** ] |

                // Verse 2 (bar 8 ends with 16th pickup "你" -> Chorus)
                "v2:1" Word [ _* "拿"* "着"* "你"* _*** ] |
                "v2:2" Word [ "给"* "的"* "照"* "片"* _*** ] |
                "v2:3" Word [ _* "熟"* "悉"* "的"* "那"* "一"** "条"* ] |
                "v2:4" Word [ "街"*** _*** ] |
                "v2:5" Word [ "只"** "是"* "没"*** "了"* ] |
                "v2:6" Word [ "你"* "的"* "画"* "面"*** "我" "们" ] |
                "v2:7" Word [ "回"** "不"*+ "到" _** "那"* "天"* ] |
                "v2:8" Word [ _*** _**+ _ "你" ] |

                // Chorus (16 bars: bars 21-36 on engraved sheet)
                "c:1" Word [ "会"* "不"* "会"* "忽"* "然"* "的"** "出"* ] |
                "c:2" Word [ "现"*** _*** ] |
                "c:3" Word [ _* "在"* "街"* "角"* "的"* "咖"** "啡"* ] |
                "c:4" Word [ "店"** _*** _*+ "我" ] |
                "c:5" Word [ "会"* "带"* "着"* "笑"* "脸"** _** ] |
                "c:6" Word [ "挥"* "手"* "寒"* "暄"*** "和"* ] |
                "c:7" Word [ "你"** _** "坐"* "着"* "聊"* "聊"* ] |
                "c:8" Word [ "天"** _*** "我"*+ "多" ] |
                "c:9" Word [ "么"* "想"* "和"* "你"* "见"* "一"** "面"* ] |
                "c:10" Word [ _*** _*** ] |
                "c:11" Word [ _* "看"* "看"* "你"* "最"* "近"** "改"* ] |
                "c:12" Word [ "变"** _*** _*+ "不" ] |
                "c:13" Word [ "再"* "去"* "说"* "从"* "前"** _** ] |
                "c:14" Word [ "只"* "是"* "寒"* "暄"*** "对"* ] |
                "c:15" Word [ "你"** "说"* "一"* "句"**+ "只" "是" ] |
                "c:16" Word [ "说"**+ "一"* "句"* "好"* "久"* "不"* ] |

                // Outro (bars 37-39: tacet melisma -> "见" -> ring out)
                "o:1" Word [ _*** _*** ] |
                "o:2" Word [ "见"*** _*** ] |
                "o:3" Word [ _*** _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:2" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ; "i:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:4" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "F" 1 @ 1 ; "F,G" | @ 2 ]
                    guitar [ "F" 1 @ 1 ; "F,G" | @ 2 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "G" 1 @ 1 ; "C" 1 @ 2 ]
                    guitar [ "G" 1 @ 1 ; "C" 1 @ 2 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Em,Am" | ]
                    guitar [ "Em,Am" | ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "c:13" | ]
                } {
                    chord [ "Em,Am" | ]
                    guitar [ "Em,Am" | ]
                    lyrics [ "c:14" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "G,F" | ]
                    guitar [ "G,F" | ]
                    lyrics [ "c:16" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:3" | ]
                }
            ]}
        ]
        Form: intro verse verse chorus outro
    }
}
