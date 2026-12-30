use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 一场游戏一场梦 - 王杰 (Wang Jie)
// Source: Guitar-Books-07.pdf pp.36-37 (book pp.360-361)
// Lang: CN
// Status: playtest
// Tags: mandopop, ballad, classic, 80s
// Tier 2: Songbook + 8-bar Iconic Fingerstyle Intro TAB (G Major, Capo 0, 4/4, 76 BPM)
pub fn new_tab() -> Tab {
    tab! {
        "0e180419-7896-4cdb-b686-a2683e15a36a"
        Meta: G Major 4 _4 76
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "Em" Chord ( 6: 3- 5 )
                "C" Chord ( 4: 3 5 )
                "D" Chord ( 5: 3 5 )
                $duration = _1_2
                "G,Bm" Chord [ ( 1: 3 5 ) ( 3: 3- 5 ) ] |
                "Bm,Em" Chord [ ( 3: 3- 5 ) ( 6: 3- 5 ) ] |
                "C,D" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "D,D7" Chord [ ( 5: 3 5 ) ( 5: 3 5 7- ) ] |
                "G,D" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "C,G" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                "C,Bm" Chord [ ( 4: 3 5 ) ( 3: 3- 5 ) ] |
                "D,C" Chord [ ( 5: 3 5 ) ( 4: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "G" Shape ( 3 2 0 0 0 3 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "C" Shape ( _ 3 2 0 1 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                "o:end" Pick [ (6 5 4 3 2 1) ] |
                $duration = _1_2
                "G,Bm"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "Bm;1" Shape ( _ 0 2 2 1 0 ) +2 |
                "Bm,Em"
                    "Bm;2" Shape ( _ 0 2 2 1 0 ) +2
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "C,D"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                "D,D7"
                    "D;2" Shape ( _ _ 0 2 3 2 )
                    "D7;1" Shape ( _ _ 0 2 1 2 ) |
                "G,D"
                    "G;2" Shape ( 3 2 0 0 0 3 )
                    "D;3" Shape ( _ _ 0 2 3 2 ) |
                "C,G"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "G;3" Shape ( 3 2 0 0 0 3 ) |
                "C,Bm"
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "Bm;3" Shape ( _ 0 2 2 1 0 ) +2 |
                "D,C"
                    "D;4" Shape ( _ _ 0 2 3 2 )
                    "C;4" Shape ( _ 3 2 0 1 0 ) |
                $duration = _1_8
                "i:1" Pick [ (6@3 2@3) 2@0 3@2, 2@0, (6@3 2@0) 4@0 3@0 1@3 2@1 ] |
                "i:2" Pick [ (5@3 2@1) 4@2 3@0 2@0 4@2 3@0 _, 2@0, 2@1, 2@3, ] |
                "i:4" Pick [ (5@3 2@1) 4@2 3@0 4@2 2@3 2@3 3@2 2@0 ] |
                "i:6" Pick [ (5@3 2@1) 4@2 3@0 2@0 4@2 3@0 _ 2@1, 2@0, ] |
                "i:7" Pick [ (4@0 3@2) 4@0 3@2 2@3, 2@1, (5@3 2@1) 4@2 3@0 2@0, 3@0, ] |
                "i:8" Pick [ (6@3 3@0) 4@0 2@1 3@0 (6@3 4@0 3@0 2@0 1@3 **) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Verse (Pass 1 & Pass 2)
                "v1:1" Word [ _ "不" "要" "谈" "什" "么" "分" "离"** _ "我" "不" "会"* ] |
                "v2:1" Word [ _ "不" "要" "说" "愿" "不" "愿" "意"** _ "我" "不" "会"* ] |
                "v1:2" Word [ "因" "为" "这" "样"*+ "而"* "哭"** "泣，"** ] |
                "v2:2" Word [ "因" "为" "这" "样"*+ "而"* "在"** "意，"** ] |
                "v:3"  Word [ _* "那"* "只"* "是"* "昨" "夜" "的"* "一"* "场"* ] |
                "v1:4" Word [ "梦"* "而"* "已；"** _*** ] |
                "v2:4" Word [ "游"* "戏。"**+ _** _ "那" "只" "是" ] |
                // Pre-Chorus (Pass 1 & Pass 2)
                "pc1:1" Word [ "一" "场" "游" "戏" "一" "场" "梦，"** _* _ "虽" "然" "你" ] |
                "pc2:1" Word [ "一" "场" "游" "戏" "一" "场" "梦，"** _* _ "不" "要" "把" ] |
                "pc1:2" Word [ "影"* "子"* "还" "出" "现" "我" "眼"* "里，"** "在"* ] |
                "pc2:2" Word [ "残"* "缺"* "的" "爱" "留" "在" "这"* "里，"** "在"* ] |
                "pc1:3" Word [ "我" "的" "歌" "声" "中"* "早"* "已"* "没"* "有"* "你；"* ] |
                "pc2:3" Word [ "两" "个" "人" "的" "世"* "界"* "里"* "不"* "该"* "有"* ] |
                "pc1:4" Word [ @ ""*** _** _ "那" "只" "是" ] |
                "pc2:4" Word [ "你"*** _* "喔！"**+ ] |
                // Chorus (D.S. repeat)
                "c:1" Word [ "为"* "什" "么" "道" "别" "离，"** _**+ ] |
                "c:2" Word [ "又"* "说" "什" "么" "在" "一" "起，"*+ _**+ ] |
                "c:3" Word [ "如"* "今"** "虽" "然" "没"* "有"* "你，"*+ "我" ] |
                "c:4" Word [ "还"* "是"* "我" "自" "己，"**+ _** ] |
                "c:5" Word [ "说" "什" "么" "此" "情"* "永"* "不"* "渝，"**+ ] |
                "c:6" Word [ "说"* "什" "么" "我" "爱" "你，"**+ _** ] |
                "c:7" Word [ "如"* "今"** "依" "然" "没"* "有"* "你，"*+ "我" ] |
                "c:8" Word [ "还"* "是"**+ "我"* "自"* "己。"** ] |
                "c:9" Word [ @ ""*** _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:1" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:2" | ]
                }
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:1" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:4" | ]
                }
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:1" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:6" | ]
                }
                {
                    chord [ "D,C" | ]
                    guitar [ "D,C" | ; "i:7" | ]
                }
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:8" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "G,Bm" | ]
                    guitar [ "G,Bm" | ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:3" | ]
                }
                {
                    chord [ "D,D7" | @ 1 ]
                    guitar [ "D,D7" | @ 1 ]
                    lyrics [ "v1:4" | @ 1 ]
                }
                {
                    chord [ "D" 1 @ 2 ]
                    guitar [ "D" 1 @ 2 ]
                    lyrics [ "v2:4" | @ 2 ]
                }
            ]}
            {pre_chorus PreChorus [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "pc1:1" | @ 1 ; "pc2:1" | @ 2 ]
                }
                {
                    chord [ "Bm,Em" | ]
                    guitar [ "Bm,Em" | ]
                    lyrics [ "pc1:2" | @ 1 ; "pc2:2" | @ 2 ]
                }
                {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "pc1:3" | @ 1 ; "pc2:3" | @ 2 ]
                }
                {
                    chord [ "G" 1 @ 1 ; "G,D" | @ 2 ]
                    guitar [ "G" 1 @ 1 ; "G,D" | @ 2 ]
                    lyrics [ "pc1:4" | @ 1 ; "pc2:4" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:1" | ]
                }
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "c:2" | ]
                }
                {
                    chord [ "C,Bm" | ]
                    guitar [ "C,Bm" | ]
                    lyrics [ "c:3" | ]
                }
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "c:4" | ]
                }
                {
                    chord [ "G,Bm" | ]
                    guitar [ "G,Bm" | ]
                    lyrics [ "c:5" | ]
                }
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "c:6" | ]
                }
                {
                    chord [ "C,Bm" | ]
                    guitar [ "C,Bm" | ]
                    lyrics [ "c:7" | ]
                }
                {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "c:8" | ]
                }
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "o:end" | @ 2 ]
                    lyrics [ "c:9" | ]
                }
            ]}
        ]
        Form: intro verse verse pre_chorus pre_chorus chorus chorus
    }
}
