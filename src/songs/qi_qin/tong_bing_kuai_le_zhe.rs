use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 痛并快乐着 (Tong Bing Kuai Le Zhe) - 齐秦 (Chyi Chin)
// Source: Guitar-Books-05.pdf pp.87-92 (book pp.39-44, Key: G, Capo 0, 4/4, 120 BPM)
// Lang: CN
// Status: playtest
// Tags: mandopop, folk-rock, classic, qi-qin
// Tier 2: Photo-Books Songbook (G-shape Capo 0 + 16-bar Electric Guitar Solo TAB + Outro Licks + exact barlines)
pub fn new_tab() -> Tab {
    tab! {
        "801d8297-296a-447f-bac5-90e33f30581f"
        Meta: G Major 4 _4 120
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "Bb" Chord ( 3b: 3 5 )
                "C" Chord ( 4: 3 5 )
                "C7" Chord ( 4: 3 5 7- )
                "F" Chord ( 7b: 3 5 )
                "D" Chord ( 5: 3 5 )
                "Dadd9" Chord ( 5: 3 5 2 )
                "Dsus4" Chord ( 5: 4 5 )
                "Gsus4" Chord ( 1: 4 5 )
                "Gadd9" Chord ( 1: 3 5 2 )
                "Cadd9" Chord ( 4: 3 5 2 )
                $duration = _1_2
                "G,Gadd9" Chord [ ( 1: 3 5 ) ( 1: 3 5 2 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "G" Shape ( 3 2 0 0 0 3 )
                "Bb" Shape ( _ 0 2 2 2 0 ) +1
                "C" Shape ( _ 3 2 0 1 0 )
                "C7" Shape ( _ 3 2 3 1 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "D" Shape ( _ _ 0 2 3 2 )
                "Dadd9" Shape ( _ _ 0 2 3 0 )
                "Dsus4" Shape ( _ _ 0 2 3 3 )
                "Gsus4" Shape ( 3 2 0 0 1 3 )
                "Gadd9" Shape ( 3 2 0 2 0 3 )
                "Cadd9" Shape ( _ 3 2 0 3 0 )
                $duration = _1_2
                "G,Gadd9"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "Gadd9;1" Shape ( 3 2 0 2 0 3 ) |

                // 16-bar Electric Guitar Solo TAB (p.89)
                $duration = _1_16
                "s:1"  Pick [ 2@8*** _** 3@7* 2@8 2@6 ] |
                "s:2"  Pick [ 2@6*** 2@6** 3@5* 3@5* ] |
                "s:3"  Pick [ 3@5*** 3@5** 4@5* 4@7* ] |
                "s:4"  Pick [ 4@7*** 4@7** _* 3@7* ] |
                "s:5"  Pick [ 2@8** 2@8* 2@8* 2@8** 2@8* 2@11* ] |
                "s:6"  Pick [ 2@11*** _** 1@8 1@10 1@6 1@8 ] |
                "s:7"  Pick [ _*** _** 1@8* 1@6* ] |
                "s:8"  Pick [ _* 1@8* 1@10* 1@6* 2@8** 2@8** ] |
                "s:9"  Pick [ _*** _*+ 2@10* 1@13 1@10 1@12 ] |
                "s:10" Pick [ 1@12**+ 1@12* 1@12* 1@10* 1@10** ] |
                "s:11" Pick [ 2@11* 2@13* 2@13* 2@13* 1@13** 1@13** ] |
                "s:12" Pick [ 1@12* 1@12* _** _*** ] |
                "s:13" Pick [ _*** _*+ 2@10* 1@13 1@10 1@12 ] |
                "s:14" Pick [ 1@12**+ 1@12* 1@10* 1@10* _** ] |
                "s:15" Pick [ _** 2@3 2@6 2@3 2@5 2@5** 2@5* 2@3* ] |
                "s:16" Pick [ 3@5* 3@3 3@5 3@5 3@3 4@5 4@3 4@4* 2@3**+ ] |

                // Outro electric guitar licks (p.92)
                "o:lick1" Pick [ _*** _* 2@8* 2@10** ] |
                "o:lick2" Pick [ 2@10** 2@10* 2@10* _*** ] |
                "o:lick3" Pick [ _*** _* 1@8 1@7 2@8* 2@6* ] |
                "o:lick4" Pick [ 2@8*** _*** ] |
                "o:lick5" Pick [ _*** _* 2@10* 2@12** ] |
                "o:lick6" Pick [ 1@12* 1@12* 1@12* 1@12* 1@12* 1@10* 1@10** ] |
                "o:lick7" Pick [ 1@10** 1@10** 1@10** 1@10** ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Verse (16 bars; pass 1, 2, 3)
                "v:1"  Word [ _** "痛"* "并"* "快"* "乐"**+ ] |
                "v:2"  Word [ "快" "乐" "着"** _** _* "恨"* "恨"* ] |
                "v:3"  Word [ _** "且"* "爱"* "且"* "狂"* _** ] |
                "v:4"  Word [ _*** _*** ] |
                "v:5"  Word [ _** "痛"* "并"* "快"* "乐"**+ ] |
                "v:6"  Word [ "快" "乐" "着"** _** _* "不"* "理"* ] |
                "v:7"  Word [ "不"** "问"* "啊"* "不"* "想"** _* ] |
                "v:8"  Word [ _*** _** "恨"* "极"* ] |
                "v:9"  Word [ _*** _** "生"* "爱"* ] |
                "v:10" Word [ _*** "爱"* "极"* "又"* "生"* ] |
                "v:11" Word [ "恨"** _** _*** ] |
                "v:12" Word [ _*** _** "爱"* "从"* ] |
                "v:13" Word [ _*** _** "苦"* "的"* ] |
                "v:14" Word [ _*** "最"* "甜"* "里"* "来"* ] |
                "v:15" Word [ _*** _*** ] |
                "v1:16" Word [ _*** _*** ] |
                "v2:16" Word [ _*** _** _* "已"* ] |

                // Chorus (16 bars; passes 1 & 3 = "已经过去...", pass 2 = "已经没有...")
                "c1:1"  Word [ "经"*** _** "过"* "去"* ] |
                "c2:1"  Word [ "经"*** _** "没"* "有"* ] |
                "c1:2"  Word [ _*** _** "人"* "是"* ] |
                "c2:2"  Word [ _*** _** "人"* "变"* ] |
                "c1:3"  Word [ "复"*+ "数" "心"* "是"* "单"** "数"** ] |
                "c2:3"  Word [ "轻"*+ "薄" "心"* "变"* "落"** "魄"** ] |
                "c:4"   Word [ _*** _*** ] |
                "c1:5"  Word [ _* "浪"* "漫"* "复"* "仇"** "不"** ] |
                "c2:5"  Word [ _* "纯"* "洁"* "匕"* "首"** _** ] |
                "c1:6"  Word [ "由"** "别"* "人"* "分"** "说"** ] |
                "c2:6"  Word [ "同"*** "情"* "的"* "错"** ] |
                "c1:7"  Word [ _*** _*** ] |
                "c2:7"  Word [ "耶"** "耶"** _*** ] |
                "c:8"   Word [ _*** _** _* "像"* ] |
                "c1:9"  Word [ "流"** "沙"** "疾"* "疾"* "流"** ] |
                "c2:9"  Word [ "沼"** "泽"** "慢"* "慢"* "陷"** ] |
                "c1:10" Word [ "走"* "云"* _*** "灵"* "魂"* ] |
                "c2:10" Word [ "落"*** _** "灵"* "魂"* ] |
                "c:11"  Word [ "呼"* "唤"* "来"* "生"* "的"** "壳"** ] |
                "c:12"  Word [ _*** _*** ] |
                "c1:13" Word [ _* "又"* "冷"* "又"* "透"** "明"** ] |
                "c2:13" Word [ _* "怕"* "遗"* "忘"* "怕"** "问"** ] |
                "c1:14" Word [ _*** _** "的"* "寂"* ] |
                "c2:14" Word [ _*** _** "的"* "等"* ] |
                "c1:15" Word [ "寞"*** _*** ] |
                "c2:15" Word [ "候"*** _*** ] |
                "c1:16" Word [ _*** _*** ] |
                "c2:16" Word [ _*** _** _* "已"* ] |
            ]}
        ]
        Sections: [
            {verse Verse [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:1" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "v:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:4" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:5" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "v:6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:8" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "v:9" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:10" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:11" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:12" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "v:13" | ]
                } {
                    chord [ "C" 1 @ 1 2 ; "F" 1 @ 3 ]
                    guitar [ "C" 1 @ 1 2 ; "F" 1 @ 3 ]
                    lyrics [ "v:14" | ]
                } {
                    chord [ "G" 1 @ 1 2 ; "C" 1 @ 3 ]
                    guitar [ "G" 1 @ 1 2 ; "C" 1 @ 3 ]
                    lyrics [ "v:15" | ]
                } {
                    chord [ "G" 1 @ 1 2 ; "C" 1 @ 3 ]
                    guitar [ "G" 1 @ 1 2 ; "C" 1 @ 3 ]
                    lyrics [ "v1:16" | @ 1 3 ; "v2:16" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:1" | @ 1 3 ; "c2:1" | @ 2 ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "c1:2" | @ 1 3 ; "c2:2" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c1:3" | @ 1 3 ; "c2:3" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "c1:5" | @ 1 3 ; "c2:5" | @ 2 ]
                } {
                    chord [ "C7" 1 ]
                    guitar [ "C7" 1 ]
                    lyrics [ "c1:6" | @ 1 3 ; "c2:6" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:7" | @ 1 3 ; "c2:7" | @ 2 ]
                } {
                    chord [ "G" 1 @ 1 ; "Gsus4" 1 @ 2 3 ]
                    guitar [ "G" 1 @ 1 ; "Gsus4" 1 @ 2 3 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:9" | @ 1 3 ; "c2:9" | @ 2 ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "c1:10" | @ 1 3 ; "c2:10" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "c1:13" | @ 1 3 ; "c2:13" | @ 2 ]
                } {
                    chord [ "C" 1 @ 1 ; "F" 1 @ 2 3 ]
                    guitar [ "C" 1 @ 1 ; "F" 1 @ 2 3 ]
                    lyrics [ "c1:14" | @ 1 3 ; "c2:14" | @ 2 ]
                } {
                    chord [ "Dadd9" 1 @ 1 2 ; "D" 1 @ 3 ]
                    guitar [ "Dadd9" 1 @ 1 2 ; "D" 1 @ 3 ]
                    lyrics [ "c1:15" | @ 1 3 ; "c2:15" | @ 2 ]
                } {
                    chord [ "Dsus4" 1 ]
                    guitar [ "Dsus4" 1 ]
                    lyrics [ "c1:16" | @ 1 3 ; "c2:16" | @ 2 ]
                }
            ]}
            {solo Solo [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "s:1" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ; "s:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "s:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "s:4" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "s:5" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ; "s:6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "s:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "s:8" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ; "s:9" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "s:10" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "s:11" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "s:12" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ; "s:13" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "s:14" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "s:15" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "s:16" | ]
                    lyrics [ "v2:16" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "G,Gadd9" | ]
                    guitar [ "G,Gadd9" | ]
                } {
                    chord [ "Gadd9" 1 ]
                    guitar [ "Gadd9" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:lick1" | ]
                } {
                    chord [ "G,Gadd9" | ]
                    guitar [ "G,Gadd9" | ; "o:lick2" | ]
                } {
                    chord [ "Gadd9" 1 ]
                    guitar [ "Gadd9" 1 ]
                } {
                    chord [ "Cadd9" 1 ]
                    guitar [ "Cadd9" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:lick3" | ]
                } {
                    chord [ "G,Gadd9" | ]
                    guitar [ "G,Gadd9" | ; "o:lick4" | ]
                } {
                    chord [ "Gadd9" 1 ]
                    guitar [ "Gadd9" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:lick5" | ]
                } {
                    chord [ "G,Gadd9" | ]
                    guitar [ "G,Gadd9" | ; "o:lick6" | ]
                } {
                    chord [ "Gadd9" 1 ]
                    guitar [ "Gadd9" 1 ; "o:lick7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                }
            ]}
        ]
        Form: verse verse chorus solo chorus chorus verse outro
    }
}
