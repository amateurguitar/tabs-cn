use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 你的背包 (Your Backpack) - 陈奕迅 (Eason Chen)
// Source: Obsidian Notes/Learnings/Guitar/Tabs/Misc_3.md (L262-L309, 1=E 4/4)
// Lang: CN
// Status: playtest
// Tags: mandopop, ballad, eason
// Tier 1: Merged Songbook (Intro + Verse x2 + Chorus x2 + Outro)
pub fn new_tab() -> Tab {
    tab! {
        "a47c3e91-6f12-4d85-9b30-2e8c5a1f7d42"
        Meta: E Major 4 _4 74
        Tracks: [
            {chord Chord [
                $duration = _1
                "E" Chord ( 1: 3 5 )
                "E11+" Chord ( 1: 3- 4+ 5 )
                "#F7" Chord ( 2: 3 5 7- )
                "A" Chord ( 4: 3 5 )
                "B" Chord ( 5: 3 5 )
                "#Cm" Chord ( 6: 3- 5 )
                "#Fm" Chord ( 2: 3- 5 )
                $duration = _1_2
                "#Cm,B" Chord [ ( 6: 3- 5 ) ( 5: 3 5 ) ] |
                "#Fm,#Cm" Chord [ ( 2: 3- 5 ) ( 6: 3- 5 ) ] |
                "#Fm,B" Chord [ ( 2: 3- 5 ) ( 5: 3 5 ) ] |
                "Amaj7,#Gm" Chord [ ( 4: 3 5 7 ) ( 3: 3- 5 ) ] |
                "E,E11+" Chord [ ( 1: 3 5 ) ( 1: 3- 4+ 5 ) ] |
                "A,B" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "E" Shape ( 0 2 2 1 0 0 )
                "E11+" Shape ( 0 2 2 3 0 0 )
                "#F7" Shape ( 0 2 0 1 0 0 ) +2
                "A" Shape ( _ 0 2 2 2 0 )
                "B" Shape ( _ 0 2 2 2 0 ) +2
                "#Cm" Shape ( _ 0 2 2 1 0 ) +4
                "#Fm" Shape ( 0 2 2 0 0 0 ) +2
                $duration = _1_2
                "#Cm,B"
                    "#Cm;1" Shape ( _ 0 2 2 1 0 ) +4
                    "B;1" Shape ( _ 0 2 2 2 0 ) +2 |
                "#Fm,#Cm"
                    "#Fm;1" Shape ( 0 2 2 0 0 0 ) +2
                    "#Cm;2" Shape ( _ 0 2 2 1 0 ) +4 |
                "#Fm,B"
                    "#Fm;2" Shape ( 0 2 2 0 0 0 ) +2
                    "B;2" Shape ( _ 0 2 2 2 0 ) +2 |
                "Amaj7,#Gm"
                    "Amaj7;1" Shape ( _ 0 2 1 2 0 )
                    "#Gm;1" Shape ( 0 2 2 0 0 0 ) +4 |
                "E,E11+"
                    "E;1" Shape ( 0 2 2 1 0 0 )
                    "E11+;1" Shape ( 0 2 2 3 0 0 ) |
                "A,B"
                    "A;1" Shape ( _ 0 2 2 2 0 )
                    "B;3" Shape ( _ 0 2 2 2 0 ) +2 |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1
                "v1:1" Word [ "一" "九" "九" "五" "年" "我" "们" "在" ] |
                "v1:2" Word [ "机" "场" "的" "车" "站"** ] |
                "v1:3" Word [ "你" "借" "我" "而" "我" "不" "想" "归" ] |
                "v1:4" Word [ "还"**+ _* ] |
                "v1:5" Word [ "那" "个" "背" "包" "载" "满" "纪" "念" ] |
                "v1:6" Word [ "品" "和" "患" "难"** _ ] |
                "v1:7" Word [ "还" "有" "摩" "擦" "留" "下" "的" "图" ] |
                "v1:8" Word [ "案"**+ _* ] |

                // Verse 2
                "v2:1" Word [ "背" "了" "六" "年" "半" "我" "每" "一" ] |
                "v2:2" Word [ "天" "陪" "它" "上" "班"** ] |
                "v2:3" Word [ "你" "借" "我" "我" "就" "为" "你" "保" ] |
                "v2:4" Word [ "管"**+ _* ] |
                "v2:5" Word [ "我" "的" "朋" "友" "都" "说" "它" "旧" ] |
                "v2:6" Word [ "的" "很" "好" "看"** _ ] |
                "v2:7" Word [ "遗" "憾" "是" "它" "已" "与" "你" "无" ] |
                "v2:8" Word [ "关"**+ _* ] |

                // Chorus 1
                "c1:1" Word [ "你" "的" "背" "包"* _ "背" "到" ] |
                "c1:2" Word [ "现" "在" "还" "没" "烂"** ] |
                "c1:3" Word [ "却" "成" "为" "我" "身" "体" "另" "一" ] |
                "c1:4" Word [ "半"**+ _* ] |
                "c1:5" Word [ "千" "金" "不" "换"* _ "它" "已" ] |
                "c1:6" Word [ "熟" "悉" "我" "的" "汗"** ] |
                "c1:7" Word [ "它" "是" "我" "肩" "膀" "上" "的" "指" ] |
                "c1:8" Word [ "环"**+ _* ] |

                // Chorus 2
                "c2:1" Word [ "你" "的" "背" "包"* _ "让" "我" ] |
                "c2:2" Word [ "走" "的" "好" "缓" "慢"** ] |
                "c2:3" Word [ "总" "有" "一" "天" "陪" "着" "我" "腐" ] |
                "c2:4" Word [ "烂"**+ _* ] |
                "c2:5" Word [ "你" "的" "背" "包"* _ "对" "我" ] |
                "c2:6" Word [ "沉" "重" "的" "审" "判"** ] |
                "c2:7" Word [ "借" "了" "东" "西" "为" "什" "么" "不" ] |
                "c2:8" Word [ "还"**+ _* ] |

                // Outro
                "o:1" Word [ "借" "了" "东" "西" "为" "什" "么" "不" ] |
                "o:2" Word [ "还"*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                } {
                    chord [ "E11+" 1 ]
                    guitar [ "E11+" 1 ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                } {
                    chord [ "E11+" 1 ]
                    guitar [ "E11+" 1 ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "#F7" 1 ]
                    guitar [ "#F7" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "#Cm,B" | ]
                    guitar [ "#Cm,B" | ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "#Fm,#Cm" | ]
                    guitar [ "#Fm,#Cm" | ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "A" 1 @ 1 ; "#Fm,B" | @ 2 ]
                    guitar [ "A" 1 @ 1 ; "#Fm,B" | @ 2 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "B" 1 @ 1 ; "E" 1 @ 2 ]
                    guitar [ "B" 1 @ 1 ; "E" 1 @ 2 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "Amaj7,#Gm" | ]
                    guitar [ "Amaj7,#Gm" | ]
                    lyrics [ "c1:1" | @ 1 ; "c2:1" | @ 2 ]
                } {
                    chord [ "#Cm" 1 ]
                    guitar [ "#Cm" 1 ]
                    lyrics [ "c1:2" | @ 1 ; "c2:2" | @ 2 ]
                } {
                    chord [ "#Fm,B" | ]
                    guitar [ "#Fm,B" | ]
                    lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "c1:4" | @ 1 ; "c2:4" | @ 2 ]
                } {
                    chord [ "Amaj7,#Gm" | ]
                    guitar [ "Amaj7,#Gm" | ]
                    lyrics [ "c1:5" | @ 1 ; "c2:5" | @ 2 ]
                } {
                    chord [ "#Cm" 1 ]
                    guitar [ "#Cm" 1 ]
                    lyrics [ "c1:6" | @ 1 ; "c2:6" | @ 2 ]
                } {
                    chord [ "#Fm,B" | ]
                    guitar [ "#Fm,B" | ]
                    lyrics [ "c1:7" | @ 1 ; "c2:7" | @ 2 ]
                } {
                    chord [ "E,E11+" | ]
                    guitar [ "E,E11+" | ]
                    lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "A,B" | ]
                    guitar [ "A,B" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "E,E11+" | ]
                    guitar [ "E,E11+" | ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus outro
    }
}
