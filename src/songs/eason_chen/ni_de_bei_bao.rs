use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 你的背包 (Your Backpack) - 陈奕迅 (Eason Chen)
// Source: 大伟吉他教室 原版听译弹唱谱 (文奇听译, 1=E, Capo 0, 4/4, ♩=63) — 52cmajor.com/tab/72415682514251782
// Lang: CN
// Status: playtest
// Tags: mandopop, ballad, eason
// Tier 1: Accurate Engraved Songbook (Original E-key open-string voicings + exact barlines & pickups)
pub fn new_tab() -> Tab {
    tab! {
        "a47c3e91-6f12-4d85-9b30-2e8c5a1f7d42"
        Meta: E Major 4 _4 63
        Tracks: [
            {chord Chord [
                $duration = _1
                "E" Chord ( 1: 3 5 )
                "#F7add11/E" Chord ( 2: 3 5 7- 4 /7- )
                "Aadd9/E" Chord ( 4: 2 3 5 /5 )
                "Aadd9" Chord ( 4: 2 3 5 )
                "B7sus4" Chord ( 5: 4 5 7- )
                "B9sus4" Chord ( 5: 2 4 5 7- )
                $duration = _1_2
                "#Cm7,B6" Chord [ ( 6: 3- 5 7- ) ( 5: 3 5 6 ) ] |
                "#Fm7,#Cm7" Chord [ ( 2: 3- 5 7- ) ( 6: 3- 5 7- ) ] |
                "#Gm7,#Cm7" Chord [ ( 3: 3- 5 7- ) ( 6: 3- 5 7- ) ] |
                "#Fm7,B9sus4" Chord [ ( 2: 3- 5 7- ) ( 5: 2 4 5 7- ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "E" Shape ( 0 2 2 1 0 0 )
                "#F7add11/E" Shape ( 0 4 4 3 0 0 )
                "Aadd9/E" Shape ( 0 0 7 6 0 0 )
                "Aadd9" Shape ( _ 0 7 6 0 0 )
                "B7sus4" Shape ( _ 2 2 2 0 0 )
                "B9sus4" Shape ( _ 2 2 2 2 2 )
                $duration = _1_2
                "#Cm7,B6"
                    "#Cm7;1" Shape ( _ 0 2 0 1 0 ) +4
                    "B6;1" Shape ( _ 2 4 4 4 4 ) |
                "#Fm7,#Cm7"
                    "#Fm7;1" Shape ( 0 2 0 0 0 0 ) +2
                    "#Cm7;2" Shape ( _ 0 2 0 1 0 ) +4 |
                "#Gm7,#Cm7"
                    "#Gm7;1" Shape ( 0 2 0 0 0 0 ) +4
                    "#Cm7;3" Shape ( _ 0 2 0 1 0 ) +4 |
                "#Fm7,B9sus4"
                    "#Fm7;2" Shape ( 0 2 0 0 0 0 ) +2
                    "B9sus4;1" Shape ( _ 2 2 2 2 2 ) |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Verse 1 (bars 5-12 on engraved sheet)
                "v1:1" Word [ _* "一" "九" "九"* "五" "年"*+ _* "我"* "们"* ] |
                "v1:2" Word [ "在"* "机"* "场"* "的" "车"*+ "站"* _*+ "你" ] |
                "v1:3" Word [ "借" "我"*+ _* "而" "我" "不"* "想"* "归"* "还"* ] |
                "v1:4" Word [ _*** _** "那"* "个"* ] |
                "v1:5" Word [ "背"** "包"** "载"*+ "满"** "纪" ] |
                "v1:6" Word [ "念"* "品"* "和"* "患" "难" _** _*+ "还" ] |
                "v1:7" Word [ "有"* "摩"* "擦"* "留" "下"*+ "的"** "图"* ] |
                "v1:8" Word [ "案"*** _** "你"* "的"* ] |

                // Verse 2 (bars 24-31 on engraved sheet)
                "v2:1" Word [ _* "背" "了" "六"* "年" "半"*+ _* "我"* "每"* ] |
                "v2:2" Word [ "一"* "天"* "陪"* "它" "上"*+ "班"* _*+ "你" ] |
                "v2:3" Word [ "借" "我"*+ _* "我" "就" "为"* "你"* "保"* "管"* ] |
                "v2:4" Word [ _*** _** "我"* "的"* ] |
                "v2:5" Word [ "朋"** "友"** "都"*+ "说"** "它" ] |
                "v2:6" Word [ "旧"* "的"* "很"* "好" "看" _** _*+ "遗" ] |
                "v2:7" Word [ "憾" "的" "是"* "它"* "已" "经"*+ "与" "你"*+ "无"* ] |
                "v2:8" Word [ "关"*** _** "你"* "的"* ] |

                // Chorus 1 (bars 13-20 on engraved sheet)
                "c1:1" Word [ "背"** "包"** _** _*+ "背" ] |
                "c1:2" Word [ "到"* "现" "在" "还"* "没" "烂" _** _*+ "却" ] |
                "c1:3" Word [ "成"* "为"* "我"* "身"* "体"* "另"* "一"* "半"* ] |
                "c1:4" Word [ _*** _** "千"* "金"* ] |
                "c1:5" Word [ "不"** "换"** _** _*+ "它" ] |
                "c1:6" Word [ "已" "熟" "悉" "我" "的"* "汗"* _** _*+ "它" ] |
                "c1:7" Word [ "是"* "我"* "肩"* "膀"** "上" "的" _*+ "指" ] |
                "c1:8" Word [ "环"*** _*** ] |

                // Chorus 2 (bars 32-39 on engraved sheet)
                "c2:1" Word [ "背"** "包"** _** _*+ "让" ] |
                "c2:2" Word [ "我"* "走" "的" "好"* "缓" "慢" _** _*+ "总" ] |
                "c2:3" Word [ "有"* "一"* "天"* "陪"* "着"* "我"* "腐"* "烂"* ] |
                "c2:4" Word [ _*** _** "你"* "的"* ] |
                "c2:5" Word [ "背"** "包"** _** _*+ "对" ] |
                "c2:6" Word [ "我"* "沉" "重" "的"* "审" "判" _** _*+ "借" ] |
                "c2:7" Word [ "了"* "东"* "西"* "为"** "什" "么" _*+ "不" ] |
                "c2:8" Word [ "还"*** _** _*+ "借" ] |

                // Outro (bars 40-44 on engraved sheet)
                "o:1" Word [ "了"* "东"* "西"* "为"** "什" "么" _*+ "不" ] |
                "o:2" Word [ "还"*** _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                } {
                    chord [ "#F7add11/E" 1 ]
                    guitar [ "#F7add11/E" 1 ]
                } {
                    chord [ "Aadd9/E" 1 ]
                    guitar [ "Aadd9/E" 1 ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "#F7add11/E" 1 ]
                    guitar [ "#F7add11/E" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "Aadd9" 1 ]
                    guitar [ "Aadd9" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "#Cm7,B6" | ]
                    guitar [ "#Cm7,B6" | ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "#Fm7,#Cm7" | ]
                    guitar [ "#Fm7,#Cm7" | ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Aadd9" 1 ]
                    guitar [ "Aadd9" 1 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "B7sus4" 1 @ 1 ; "B9sus4" 1 @ 2 ]
                    guitar [ "B7sus4" 1 @ 1 ; "B9sus4" 1 @ 2 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "Aadd9" 1 ]
                    guitar [ "Aadd9" 1 ]
                    lyrics [ "c1:1" | @ 1 ; "c2:1" | @ 2 ]
                } {
                    chord [ "#Gm7,#Cm7" | ]
                    guitar [ "#Gm7,#Cm7" | ]
                    lyrics [ "c1:2" | @ 1 ; "c2:2" | @ 2 ]
                } {
                    chord [ "#Fm7,B9sus4" | ]
                    guitar [ "#Fm7,B9sus4" | ]
                    lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "c1:4" | @ 1 ; "c2:4" | @ 2 ]
                } {
                    chord [ "Aadd9" 1 ]
                    guitar [ "Aadd9" 1 ]
                    lyrics [ "c1:5" | @ 1 ; "c2:5" | @ 2 ]
                } {
                    chord [ "#Gm7,#Cm7" | ]
                    guitar [ "#Gm7,#Cm7" | ]
                    lyrics [ "c1:6" | @ 1 ; "c2:6" | @ 2 ]
                } {
                    chord [ "#Fm7,B9sus4" | ]
                    guitar [ "#Fm7,B9sus4" | ]
                    lyrics [ "c1:7" | @ 1 ; "c2:7" | @ 2 ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ]
                }
            ]}
            {interlude Interlude [
                {
                    chord [ "#F7add11/E" 1 ]
                    guitar [ "#F7add11/E" 1 ]
                } {
                    chord [ "Aadd9/E" 1 ]
                    guitar [ "Aadd9/E" 1 ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "#Fm7,B9sus4" | ]
                    guitar [ "#Fm7,B9sus4" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "#F7add11/E" 1 ]
                    guitar [ "#F7add11/E" 1 ]
                } {
                    chord [ "Aadd9/E" 1 ]
                    guitar [ "Aadd9/E" 1 ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                }
            ]}
        ]
        Form: intro verse chorus interlude verse chorus outro
    }
}
