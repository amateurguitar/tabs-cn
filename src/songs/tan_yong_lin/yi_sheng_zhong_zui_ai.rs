use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 一生中最爱 (Greatest Love of My Life) - 谭咏麟 (Alan Tam)
// Source: 侍书琴社 C调高清弹唱谱 (1=Eb, 选调 1=C, Capo 3, 4/4) — 52cmajor.com/tab/72415682513305607
// Lang: CN
// Status: playtest
// Tags: cantopop, ballad, classic, alan-tam
// Tier 2: Accurate Engraved Songbook (C-shape Capo 3 + Intro/Interlude TAB + exact D.S./volta form)
pub fn new_tab() -> Tab {
    tab! {
        "3e82f4da-6bca-4ac3-9f03-0205db2c1a71"
        Meta: C Major 4 _4 72
        Tracks: [
            {chord Chord [
                $duration = _1
                "Cadd9" Chord ( 1: 3 5 9 )
                "Aadd9" Chord ( 6: 3- 5 9 )
                "C" Chord ( 1: 3 5 )
                "F" Chord ( 4: 3 5 )
                "G" Chord ( 5: 3 5 )
                $duration = _1_2
                "G,Am" Chord [ ( 5: 3 5 ) ( 6: 3- 5 ) ] |
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "C,G" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "Am,F" Chord [ ( 6: 3- 5 ) ( 4: 3 5 ) ] |
                "F,C" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                "Am,Em" Chord [ ( 6: 3- 5 ) ( 3: 3- 5 ) ] |
                "Am,F,C"
                    $duration = _1_2 Chord ( 6: 3- 5 )
                    $duration = _1_4 Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                $duration = _1_4
                "C,G,Am,G" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ( 6: 3- 5 ) ( 5: 3 5 ) ] |
                "G,F,G"
                    $duration = _1_2 Chord ( 5: 3 5 )
                    $duration = _1_4 Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "C,F,G"
                    $duration = _1_2 Chord ( 1: 3 5 )
                    $duration = _1_4 Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "Aadd9,G"
                    $duration = D_1_2 Chord ( 6: 3- 5 9 )
                    $duration = _1_4 Chord ( 5: 3 5 ) |
            ]}
            {guitar Guitar [
                Fretboard capo: 3
                $duration = _1
                "Cadd9" Shape ( _ 3 2 0 3 0 )
                "Aadd9" Shape ( _ 0 2 2 0 0 )
                "C" Shape ( _ 3 2 0 1 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "G" Shape ( 3 2 0 0 0 3 )
                $duration = _1_2
                "G,Am"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                "F,G"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "C,G"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "G;3" Shape ( 3 2 0 0 0 3 ) |
                "Am,F"
                    "Am;2" Shape ( _ 0 2 2 1 0 )
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1 |
                "F,C"
                    "F;3" Shape ( 0 2 2 1 0 0 ) +1
                    "C;2" Shape ( _ 3 2 0 1 0 ) |
                "Am,Em"
                    "Am;3" Shape ( _ 0 2 2 1 0 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "Am,F,C"
                    $duration = _1_2 "Am;4" Shape ( _ 0 2 2 1 0 )
                    $duration = _1_4 "F;4" Shape ( 0 2 2 1 0 0 ) +1
                    "C;3" Shape ( _ 3 2 0 1 0 ) |
                $duration = _1_4
                "C,G,Am,G"
                    "C;4" Shape ( _ 3 2 0 1 0 )
                    "G;4" Shape ( 3 2 0 0 0 3 )
                    "Am;5" Shape ( _ 0 2 2 1 0 )
                    "G;5" Shape ( 3 2 0 0 0 3 ) |
                "G,F,G"
                    $duration = _1_2 "G;6" Shape ( 3 2 0 0 0 3 )
                    $duration = _1_4 "F;5" Shape ( 0 2 2 1 0 0 ) +1
                    "G;7" Shape ( 3 2 0 0 0 3 ) |
                "C,F,G"
                    $duration = _1_2 "C;5" Shape ( _ 3 2 0 1 0 )
                    $duration = _1_4 "F;6" Shape ( 0 2 2 1 0 0 ) +1
                    "G;8" Shape ( 3 2 0 0 0 3 ) |
                "Aadd9,G"
                    $duration = D_1_2 "Aadd9;1" Shape ( _ 0 2 2 0 0 )
                    $duration = _1_4 "G;9" Shape ( 3 2 0 0 0 3 ) |
                $duration = _1_16
                // Signature piano-adapted Intro / Interlude fingerstyle TAB (侍书琴社 p.1 & p.2)
                "i:1" Pick [ (5@3 4@2 3@0 2@3 *) 1@0 1@0 1@0 2@3 1@0* 1@0**+ 2@0* ] |
                "i:2" Pick [ (5@0 2@0 *) 2@1* 2@1* 2@1* (4@2 3@2 **) (4@2 3@2 *) (6@3 2@0 *) ] |
                "i:4" Pick [ (5@0 2@0 *) 2@1* 2@1* 2@1* (4@2 3@2 *) (4@2 3@2 *) (6@3 2@0 *) 2@3* ] |
                "i:5" Pick [ (4@0 3@0 **) 3@0 3@2 2@3 2@1 (5@0 3@0 **) _ 4@2 3@0 2@0 ] |
                "i:6" Pick [ (4@3 3@2 2@1 **+) 2@1* (4@0 3@0 2@3 **) (4@0 3@0 2@3 *) _* ] |
                "m:4" Pick [ (5@0 2@0 *) 2@1* 2@1* 2@1* (4@2 3@2 *) (4@2 3@2 *) (6@3 3@0 2@0 **) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Intro bar 6 pickup -> Verse 1
                "i:6" Word [ _*** _** _* "如"* ] |

                // Verse 1 (pass 1)
                "v1:1" Word [ "果" "痴" "痴" "地" "等"* "某" "日" "终" "于" "可" "等" "到"* "一" "生" ] |
                "v1:2" Word [ "中"* "最"* "爱"*** _*+ "谁" ] |
                "v1:3" Word [ "介" "意" "你" "我" "这"* "段" "情" "每" "每" "碰" "上" "了"* "意" "外" ] |
                "v1:4" Word [ "不"* "清" "楚" "未"** "来"**+ "何"* ] |
                "v1:5" Word [ "曾"**+ "愿"* "意"*** ] |
                "v1:6" Word [ "我"* "心"* "中"* "所"* "爱"*** ] |
                "v1:7" Word [ _* "每"* "天"*+ "要" "孤"* "单"* "看"** ] |
                "v1:8" Word [ "海"*** _** _*+ "宁" ] |

                // Verse 2 (pass 2 & D.S. pass 3)
                "v2:1" Word [ "愿" "一" "生" "都" "不"* "说" "话" "都" "不" "想" "讲" "假"* "说" "话" ] |
                "v2:2" Word [ "欺"* "骗"* "你"*** _*+ "留" ] |
                "v2:3" Word [ "意" "到" "你" "我" "这"* "段" "情" "你" "会" "发" "觉" "间"* "隔" "着" ] |
                "v2:4" Word [ "一"* "点" "点" "距"** "离"**+ "无"* ] |
                "v2:5" Word [ "言"**+ "地"* "爱"*** ] |
                "v2:6" Word [ "我"* "偏"* "不"* "敢"* "说"*** ] |
                "v2:7" Word [ _* "说"* "一"*+ "句" "想"* "跟"* "你"* "一"* ] |
                "v2:8" Word [ "起"*** _** _* "喔"* ] |

                // Pre-Chorus (1 bar bridge into Chorus)
                "p:1" Word [ "喔"*** _** _*+ "如" ] |

                // Chorus (8 shared bars + Bar 9 volta 1 / volta 2 / final)
                "c:1" Word [ "真"** _*+ "如" "假"** _*+ "如" ] |
                "c:2" Word [ "可" "分" "身" "饰" "演"* "自"* "己"** _*+ "会" ] |
                "c:3" Word [ "将" "心" "中" "的" "温"* "柔"* "献"* "出"* "给"* "你"* ] |
                "c:4" Word [ "唯"* "有"* "的"* "知"* "己"** _*+ "如" ] |
                "c:5" Word [ "痴"** _*+ "如" "醉"** _*+ "还" ] |
                "c:6" Word [ "盼" "你" "懂" "珍" "惜"* "自"* "己"** _*+ "有" ] |
                "c:7" Word [ "天" "即" "使"* "分"* "离"* "我"* "都"* "想"* "你"* ] |
                "c:8" Word [ "我"*** "真"**+ "的"* ] |
                "c1:9" Word [ "想"** "你"*** _** ] |
                "c2:9" Word [ "想"** "你"*** _*+ "如" ] |
                "c3:9" Word [ "想"** "你"*** _* "如"* ] |

                // Interlude bar 4 D.S. pickup -> Verse 2
                "m:4" Word [ _*** _** _*+ "宁" ] |

                // Outro (3 bars, 渐慢结束)
                "o:1" Word [ "果" "痴" "痴" "地" "等"* "某" "日" "终" "于" "可" "等" "到"** ] |
                "o:2" Word [ "一"* "生"* "中"*** "最"** ] |
                "o:3" Word [ "爱"*** _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "Cadd9" 1 ]
                    guitar [ "Cadd9" 1 ; "i:1" | ]
                } {
                    chord [ "Aadd9" 1 ]
                    guitar [ "Aadd9" 1 ; "i:2" | ]
                } {
                    chord [ "Cadd9" 1 ]
                    guitar [ "Cadd9" 1 ; "i:1" | ]
                } {
                    chord [ "Aadd9" 1 ]
                    guitar [ "Aadd9" 1 ; "i:4" | ]
                } {
                    chord [ "G,Am" | ]
                    guitar [ "G,Am" | ; "i:5" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ; "i:6" | ]
                    lyrics [ "i:6" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 3 ]
                } {
                    chord [ "Am,F,C" | ]
                    guitar [ "Am,F,C" | ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 3 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 3 ]
                } {
                    chord [ "Am,F" | ]
                    guitar [ "Am,F" | ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 3 ]
                } {
                    chord [ "C,G,Am,G" | ]
                    guitar [ "C,G,Am,G" | ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 3 ]
                } {
                    chord [ "F,C" | ]
                    guitar [ "F,C" | ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 3 ]
                } {
                    chord [ "G,F,G" | ]
                    guitar [ "G,F,G" | ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 3 ]
                }
            ]}
            {bridge PreChorus [
                {
                    chord [ "C,F,G" | ]
                    guitar [ "C,F,G" | ]
                    lyrics [ "p:1" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Am,Em" | ]
                    guitar [ "Am,Em" | ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "F,C" | ]
                    guitar [ "F,C" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Am,Em" | ]
                    guitar [ "Am,Em" | ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "F,C" | ]
                    guitar [ "F,C" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "C" 1 @ 1 3 ; "C,F,G" | @ 2 ]
                    guitar [ "C" 1 @ 1 3 ; "C,F,G" | @ 2 ]
                    lyrics [ "c1:9" | @ 1 ; "c2:9" | @ 2 ; "c3:9" | @ 3 ]
                }
            ]}
            {interlude Interlude [
                {
                    chord [ "Cadd9" 1 ]
                    guitar [ "Cadd9" 1 ; "i:1" | ]
                } {
                    chord [ "Aadd9" 1 ]
                    guitar [ "Aadd9" 1 ; "i:2" | ]
                } {
                    chord [ "Cadd9" 1 ]
                    guitar [ "Cadd9" 1 ; "i:1" | ]
                } {
                    chord [ "Aadd9,G" | ]
                    guitar [ "Aadd9,G" | ; "m:4" | ]
                    lyrics [ "m:4" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:3" | ]
                }
            ]}
        ]
        Form: intro verse verse bridge chorus interlude verse bridge chorus chorus outro
    }
}
