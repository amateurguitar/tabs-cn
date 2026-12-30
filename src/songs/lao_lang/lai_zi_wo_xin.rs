use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 来自我心 (Lai Zi Wo Xin) - 老狼 (Lao Lang)
// Source: Guitar-Books-01.pdf pp.46-49 (民谣吉他世纪经典 pp.81-84, 1=G 4/4)
// Lang: CN
// Status: playtest
// Tags: folk, campus, classic
pub fn new_tab() -> Tab {
    tab! {
        "f5902266-88a4-4c88-a6d1-70e452118d7f"
        Meta: G Major 4 _4 126
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "D" Chord ( 5: 3 5 )
                "C" Chord ( 4: 3 5 )
                "Bm" Chord ( 3: 3- 5 )
                "G6" Chord ( 1: 3 5 6 )
                $duration = _1_2
                "D,Daug/#F" Chord [ ( 5: 3 5 ) ( 5: 3 5+ /3 ) ] |
                "Am,Cm" Chord [ ( 2: 3- 5 ) ( 4: 3- 5 ) ] |
                "Am,C" Chord [ ( 2: 3- 5 ) ( 4: 3 5 ) ] |
                $duration = _1_4
                "G,Am,Bm" Chord [ ( 1: 3 5 * ) ( 2: 3- 5 ) ( 3: 3- 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "G" Shape ( 3 2 0 0 0 3 )
                "D" Shape ( _ _ 0 2 3 2 )
                "C" Shape ( _ 3 2 0 1 0 )
                "Bm" Shape ( _ 0 2 2 1 0 ) +2
                "G6" Shape ( 3 2 0 0 0 0 )
                "o:strum" Pick [ (6 5 4 3 2 1) ] |
                $duration = _1_2
                "D,Daug/#F"
                    "D;1" Shape ( _ _ 0 2 3 2 )
                    "Daug/#F;1" Shape ( 2 _ 0 3 3 _ ) |
                "Am,Cm"
                    "Am;1" Shape ( _ 0 2 2 1 0 )
                    "Cm;1" Shape ( _ 0 2 2 1 0 ) +3 |
                "Am,C"
                    "Am;2" Shape ( _ 0 2 2 1 0 )
                    "C;1" Shape ( _ 3 2 0 1 0 ) |
                "G,Am,Bm"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    $duration = _1_4
                    "Am;3" Shape ( _ 0 2 2 1 0 )
                    "Bm;1" Shape ( _ 0 2 2 1 0 ) +2 |
                // Iconic 4-bar syncopated fingerpicked Intro TAB (p.46)
                $duration = _1_16
                "i:1" Pick [ (6@3 1@3 *) 3@0 2@0 4@0 1@2* 3@0 6@3 1@3* 1@5 4@0 1@3* 2@0 ] |
                "i:2" Pick [ (4@0 1@2 *) 3@2 2@3 4@0 1@0* 3@2 4@0 1@2* 1@3 3@2 1@2* 2@3 ] |
                "i:3" Pick [ (5@3 1@0 *) 3@0 2@1 4@2 2@3* 3@0 5@3 2@1* 2@3 4@2 1@0* 3@0 ] |
                "i:4" Pick [ (4@0 1@2 *) 3@2 2@3 4@0 1@0* 3@2 (6@2 4@0 3@3 2@3 ***) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro (bars 1-3 instrumental, bar 4 beat 4 pickup "有没有")
                "i:empty" Word [ _*** ] |
                "i:pickup" Word [ _** _* "有", "没", "有" ] |

                // Verse (8 bars)
                "v:1" Word [ "听" "到" "那", "个", "声" "音，"* _, "就", "像", "是", ] |
                "v:2" Word [ "我"* "忽", "远", "忽" "近，"* _ "告", "诉", ] |
                "v:3" Word [ "你"*+ _, "它", "来"+ "自", _ "我", "的", ] |
                "v:4" Word [ "心。"** _* _ "带", "来", ] |
                "v:5" Word [ "一" "首" "苍", "老", "的" "歌，"* _ "对", "着", ] |
                "v:6" Word [ "你"* "轻", "轻", "地" "说"* _ "我", "不", ] |
                "v:7" Word [ "在", "乎", "春" "夏" "秋" "冬" "花" "开" "花" ] |
                "v:8" Word [ "落"** _* "任", "凭", "这" ] |

                // Chorus (16 bars, D.S. repeated; bar 16 @ 1 -> Interlude, @ 2 -> Coda/Outro)
                "c:1" Word [ "夜"* "越", "来", "越" "深，"* "你", "在", "我" ] |
                "c:2" Word [ "心" "中" "越", "来", "越" "沉，"* "压" "得" ] |
                "c:3" Word [ "我"* "不", "能", "翻" "身" "做" "自", "己", "的" ] |
                "c:4" Word [ "主" "人。"*+ _* "任", "凭", "这" ] |
                "c:5" Word [ "灯"* "越", "来", "越" "昏，"* "你", "在", "我" ] |
                "c:6" Word [ "眼" "中" "越", "来", "越" "真，"* "看" "得" ] |
                "c:7" Word [ "清"*+ _, "你", "满" "脸" "的" "风" ] |
                "c:8" Word [ "尘。"**+ "任", "凭", "这" ] |
                "c:9" Word [ "天" "空" "越", "来", "越" "湛" "蓝，" "你", "在", "我" ] |
                "c:10" Word [ "身" "边" "越", "来", "越" "平" "凡，" _ "可", "是", ] |
                "c:11" Word [ "有", "些", "说" "过" "的", "话", "一", "直", "没", "能", "改"* ] |
                "c:12" Word [ "变。"** _* "任", "凭", "这" ] |
                "c:13" Word [ "旅" "程" "越", "来", "越" "孤" "单，" "你", "在", "我" ] |
                "c:14" Word [ "面" "前" "越", "来", "越" "茫" "然，" _ "丢", "不", ] |
                "c:15" Word [ "下", "的", "行" "李"* _ "是", "我", "不", "变", "的" ] |
                "c1:16" Word [ "心。"*** ] |
                "c2:16" Word [ "心"** _* "有", "没", "有" ] |

                // Interlude bar 8 pickup back to D.S. Chorus
                "int:8" Word [ _** _* "任", "凭", "这" ] |

                // Outro (reprise of Verse bars 1-4 + final G6)
                "o:4" Word [ "心。"*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:1" | ] lyrics [ "i:empty" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ; "i:2" | ] lyrics [ "i:empty" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:3" | ] lyrics [ "i:empty" | ] }
                { chord [ "D,Daug/#F" | ] guitar [ "D,Daug/#F" | ; "i:4" | ] lyrics [ "i:pickup" | ] }
            ]}
            {verse Verse [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v:2" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v:3" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v:4" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v:5" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v:6" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v:7" | ] }
                { chord [ "G,Am,Bm" | ] guitar [ "G,Am,Bm" | ] lyrics [ "v:8" | ] }
            ]}
            {chorus Chorus [
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:1" | ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "c:2" | ] }
                { chord [ "Am,Cm" | ] guitar [ "Am,Cm" | ] lyrics [ "c:3" | ] }
                { chord [ "G,Am,Bm" | ] guitar [ "G,Am,Bm" | ] lyrics [ "c:4" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:5" | ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "c:6" | ] }
                { chord [ "Am,Cm" | ] guitar [ "Am,Cm" | ] lyrics [ "c:7" | ] }
                { chord [ "G,Am,Bm" | ] guitar [ "G,Am,Bm" | ] lyrics [ "c:8" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:9" | ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "c:10" | ] }
                { chord [ "Am,C" | ] guitar [ "Am,C" | ] lyrics [ "c:11" | ] }
                { chord [ "G,Am,Bm" | ] guitar [ "G,Am,Bm" | ] lyrics [ "c:12" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:13" | ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "c:14" | ] }
                { chord [ "Am,C" | ] guitar [ "Am,C" | ] lyrics [ "c:15" | ] }
                { chord [ "D,Daug/#F" | ] guitar [ "D,Daug/#F" | ] lyrics [ "c1:16" | @ 1 ; "c2:16" | @ 2 ] }
            ]}
            {interlude Interlude [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "i:empty" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "i:empty" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "i:empty" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "i:empty" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "i:empty" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "i:empty" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "i:empty" | ] }
                { chord [ "G,Am,Bm" | ] guitar [ "G,Am,Bm" | ] lyrics [ "int:8" | ] }
            ]}
            {outro Outro [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v:2" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v:3" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "o:4" | ] }
                { chord [ "G6" 1 ] guitar [ "G6" 1 ; "o:strum" | ] lyrics [ "i:empty" | ] }
            ]}
        ]
        Form: intro verse chorus interlude chorus outro
    }
}
