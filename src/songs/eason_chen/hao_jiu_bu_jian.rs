use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 好久不见 - 陈奕迅 (Eason Chen)
// Source: Obsidian Notes/Learnings/Guitar/Tabs/Eason-Chen/好久不见.md
// Tier 1: Songbook (Merged Verse x2 + Chorus x2 with chord variations & volta endings)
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
                "G" Chord ( 5: 3 5 )
                "Dm" Chord ( 2: 3- 5 )
                "Fm" Chord ( 4: 3- 5 )
                "D" Chord ( 2: 3 5 )
                $duration = _1_2
                "C,Em" Chord [ ( 1: 3 5 ) ( 3: 3- 5 ) ] |
                "Dm,Am" Chord [ ( 2: 3- 5 ) ( 6: 3- 5 ) ] |
                "G,C" Chord [ ( 5: 3 5 ) ( 1: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "Dm" Shape ( _ _ 0 2 3 1 )
                "Fm" Shape ( 0 2 2 0 0 0 ) +1
                "D" Shape ( _ _ 0 2 3 2 )
                $duration = _1_2
                "C,Em"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "Dm,Am"
                    "Dm;1" Shape ( _ _ 0 2 3 1 )
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                "G,C"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "C;2" Shape ( _ 3 2 0 1 0 ) |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                "v1:1" Word [ _ "我" "来" "到"* "你" "的" "城" ] |
                "v1:2" Word [ "市"*** ] |
                "v1:3" Word [ _ "走" "过" "你"* "来" "时" "的" ] |
                "v1:4" Word [ "路"*** ] |
                "v1:5" Word [ _ "想" "像" "着" "没" "我" "的" "日" ] |
                "v1:6" Word [ "子"*** ] |
                "v1:7" Word [ _ "你" "是" "怎" "样"* "的" "孤" ] |
                "v1:8" Word [ "独"*** ] |
                "v2:1" Word [ _ "拿" "着" "你"* "给" "的" "照" ] |
                "v2:2" Word [ "片"*** ] |
                "v2:3" Word [ _ "熟" "悉" "的"* "那" "一" "条" ] |
                "v2:4" Word [ "街"*** ] |
                "v2:5" Word [ _ "只" "是" "没" "了" "你" "的" "画" ] |
                "v2:6" Word [ "面"*** ] |
                "v2:7" Word [ _ "我" "们" "回" "不" "到"* "那" ] |
                "v2:8" Word [ "天"*** ] |
                "c1:1" Word [ _ "你" "会" "不" "会" "忽" "然" "的" ] |
                "c1:2" Word [ "出" "现"**+ _ ] |
                "c1:3" Word [ _ "在" "街" "角"* "的" "咖" "啡" ] |
                "c1:4" Word [ "店"*** ] |
                "c1:5" Word [ _ "我" "会" "带" "着" "笑"* "脸" ] |
                "c1:6" Word [ "挥"* "手"* "寒"* "喧"* ] |
                "c1:7" Word [ _ "和" "你" "坐"* "着" "聊" "聊" ] |
                "c1:8" Word [ "天"*** ] |
                "c2:1" Word [ _ "我" "多" "么" "想"* "和" "你" ] |
                "c2:2" Word [ "见" "一" "面"**+ ] |
                "c2:3" Word [ _ "看" "看" "你"* "最" "近" "改" ] |
                "c2:4" Word [ "变"*** ] |
                "c2:5" Word [ "不" "再" "去" "说" "从"* "前"* ] |
                "c2:6" Word [ "只"* "是"* "寒"* "喧"* ] |
                "c2:7" Word [ _ "对" "你" "说"* "一"* "句" ] |
                "c2:8" Word [ _ "只" "是" "说"* "一"* "句" ] |
                "c2:9" Word [ "好"* "久"* "不"** ] |
                "c2:10" Word [ "见"*** ] |
            ]}
        ]
        Sections: [
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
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
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Am" 1 @ 1 ; "Dm" 1 @ 2 ]
                    guitar [ "Am" 1 @ 1 ; "Dm" 1 @ 2 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "G" 1 @ 1 ; "C" 1 @ 2 ]
                    guitar [ "G" 1 @ 1 ; "C" 1 @ 2 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C,Em" | ]
                    guitar [ "C,Em" | ]
                    lyrics [ "c1:1" | @ 1 ; "c2:1" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c1:2" | @ 1 ; "c2:2" | @ 2 ]
                } {
                    chord [ "Fm" 1 ]
                    guitar [ "Fm" 1 ]
                    lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:4" | @ 1 ; "c2:4" | @ 2 ]
                } {
                    chord [ "Dm,Am" | ]
                    guitar [ "Dm,Am" | ]
                    lyrics [ "c1:5" | @ 1 ; "c2:5" | @ 2 ]
                } {
                    chord [ "G,C" | ]
                    guitar [ "G,C" | ]
                    lyrics [ "c1:6" | @ 1 ; "c2:6" | @ 2 ]
                } {
                    chord [ "D" 1 @ 1 ]
                    guitar [ "D" 1 @ 1 ]
                    lyrics [ "c1:7" | @ 1 ]
                } {
                    chord [ "G" 1 @ 1 ]
                    guitar [ "G" 1 @ 1 ]
                    lyrics [ "c1:8" | @ 1 ]
                } {
                    chord [ "D" 1 @ 2 ]
                    guitar [ "D" 1 @ 2 ]
                    lyrics [ "c2:7" | @ 2 ]
                } {
                    chord [ "C" 1 @ 2 ]
                    guitar [ "C" 1 @ 2 ]
                    lyrics [ "c2:8" | @ 2 ]
                } {
                    chord [ "G" 1 @ 2 ]
                    guitar [ "G" 1 @ 2 ]
                    lyrics [ "c2:9" | @ 2 ]
                } {
                    chord [ "C" 1 @ 2 ]
                    guitar [ "C" 1 @ 2 ]
                    lyrics [ "c2:10" | @ 2 ]
                }
            ]}
        ]
        Form: verse verse chorus chorus
    }
}
