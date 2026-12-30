use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 爱的根源 - 谭咏麟
// Source: Original Cantopop ballad arrangement (G Major, no capo, 4/4, 76 BPM)
// Lang: CN
// Status: playtest
// Tags: cantopop, ballad, 1984, alan-tam
pub fn new_tab() -> Tab {
    tab! {
        "7b3e9c2a-4d1f-4a6b-8e5c-2f9a1d0b7c34"
        Meta: G Major 4 _4 76
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "D" Chord ( 5: 3 5 )
                "Em" Chord ( 6: 3- 5 )
                "C" Chord ( 4: 3 5 )
                "Am" Chord ( 2: 3- 5 )
                $duration = _1_2
                "C,D" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "G" Shape ( 3 2 0 0 0 3 )
                "D" Shape ( _ _ 0 2 3 2 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "C" Shape ( _ 3 2 0 1 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                $duration = _1_2
                "C,D"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                $duration = _1_8
                "i:1" Pick [ 6 4 3 2 3 4 3 2 ] |
                "i:2" Pick [ 4 3 2 1 2 3 2 1 ] |
                "i:3" Pick [ 5 4 3 2 3 4 3 2 ] |
                "i:4" Pick [ 5 4 3 2 3 4 3 2 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                "v1:1" Word [ "殞"* "石"* "旁"* "的"* ] |
                "v1:2" Word [ "天"* "際"* "是"* "我"* ] |
                "v1:3" Word [ "的"* "家"* "園"* _* ] |
                "v1:4" Word [ "漆"* "黑"* "的"* "天"* ] |
                "v1:5" Word [ "際"* "是"* "我"* "的"* ] |
                "v1:6" Word [ "根"* "源"* "生"* "存"* ] |
                "v1:7" Word [ "只"* "因"* "可"* "為"* ] |
                "v1:8" Word [ "你"* "生"* _** ] |
                "p1:1" Word [ "誰"* "在"* "路"* "上"* ] |
                "p1:2" Word [ "如"* "無"* "意"* "的"* ] |
                "p1:3" Word [ "想"* "結"* "識"* "我"* ] |
                "p1:4" Word [ "在"* "我"* "身"* "邊"* ] |
                "p1:5" Word [ "倚"* "靠"* "在"* "我"* ] |
                "p1:6" Word [ "身"* "旁"* _** ] |
                "p1:7" Word [ "誰"* "在"* "路"* "上"* ] |
                "p1:8" Word [ "燃"* "亮"* "著"* "我"* ] |
                "p1:9" Word [ "心"* "火"* _** ] |
                "p1:10" Word [ "停"* "無"* "限"* "溫"* ] |
                "p1:11" Word [ "暖"* "在"* "我"* "的"* ] |
                "p1:12" Word [ "心"* "窩"* "結"* "果"* ] |
                "c1:1" Word [ "閉"* "上"* "眼"* "似"* ] |
                "c1:2" Word [ "是"* "昨"* "日"* "妳"* ] |
                "c1:3" Word [ "的"* "心"* "緊"* "靠"* ] |
                "c1:4" Word [ "著"* "我"* _** ] |
                "c1:5" Word [ "讓"* "我"* "的"* "熱"* ] |
                "c1:6" Word [ "愛"* "奔"* "流"* "讓"* ] |
                "c1:7" Word [ "我"* "全"* "部"* "擁"* ] |
                "c1:8" Word [ "有"* _** _* ] |
                "c1:9" Word [ "陪"* "伴"* "我"* "到"* ] |
                "c1:10" Word [ "永"* "久"* "陪"* "伴"* ] |
                "c1:11" Word [ "我"* "信"* "愛"* "可"* ] |
                "c1:12" Word [ "永"* "久"* "到" "白" "頭"* ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ; "i:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ; "i:3" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:4" | ] }
            ]}
            {verse Verse [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v1:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:3" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:4" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:5" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v1:6" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:7" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v1:8" | ] }
            ]}
            {prechorus PreChorus [
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "p1:1" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "p1:2" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "p1:3" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "p1:4" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "p1:5" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "p1:6" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "p1:7" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "p1:8" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "p1:9" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "p1:10" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "p1:11" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "p1:12" | ] }
            ]}
            {chorus Chorus [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c1:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c1:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c1:3" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:4" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c1:5" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c1:6" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:7" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c1:8" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c1:9" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:10" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c1:11" | ] }
                { chord [ "C,D" | ] guitar [ "C,D" | ] lyrics [ "c1:12" | ] }
            ]}
            {verse2 Verse [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v1:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:3" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:4" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:5" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v1:6" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:7" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v1:8" | ] }
            ]}
            {prechorus2 PreChorus [
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "p1:1" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "p1:2" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "p1:3" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "p1:4" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "p1:5" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "p1:6" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "p1:7" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "p1:8" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "p1:9" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "p1:10" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "p1:11" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "p1:12" | ] }
            ]}
            {chorus2 Chorus [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c1:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c1:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c1:3" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:4" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c1:5" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c1:6" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:7" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c1:8" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c1:9" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:10" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c1:11" | ] }
                { chord [ "C,D" | ] guitar [ "C,D" | ] lyrics [ "c1:12" | ] }
            ]}
            {outro Outro [
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ; "i:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ; "i:3" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:4" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:1" | ] }
            ]}
        ]
        Form: intro verse prechorus chorus verse2 prechorus2 chorus2 outro
    }
}
