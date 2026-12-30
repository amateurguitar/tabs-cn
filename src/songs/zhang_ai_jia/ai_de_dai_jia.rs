use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 爱的代价 (The Price of Love) - 张艾嘉 (Sylvia Chang)
// Source: 我爱曲谱 D调吉他弹唱谱 (1=D, Capo 0, 4/4) — 52cmajor.com/tab/72415682691747840
// Lang: CN
// Status: playtest
// Tags: mandopop, folk, ballad, jonathan-lee
// Tier 2: Accurate Engraved Songbook (D-shape Capo 0 + Intro TAB + exact bar pickups)
pub fn new_tab() -> Tab {
    tab! {
        "6c63b5d5-11f1-4fc6-b95d-9404217ab73a"
        Meta: D Major 4 _4 112
        Tracks: [
            {chord Chord [
                $duration = _1
                "D" Chord ( 1: 3 5 )
                "F#m" Chord ( 3: 3- 5 )
                "Bm" Chord ( 6: 3- 5 )
                "A" Chord ( 5: 3 5 )
                "G" Chord ( 4: 3 5 )
                "Em" Chord ( 2: 3- 5 )
                $duration = _1_2
                "Em,A" Chord [ ( 2: 3- 5 ) ( 5: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "D" Shape ( _ _ 0 2 3 2 )
                "F#m" Shape ( 0 2 2 0 0 0 ) +2
                "Bm" Shape ( _ 0 2 2 1 0 ) +2
                "A" Shape ( _ 0 2 2 2 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "Em" Shape ( 0 2 2 0 0 0 )
                $duration = _1_2
                "Em,A"
                    "Em;1" Shape ( 0 2 2 0 0 0 )
                    "A;1" Shape ( _ 0 2 2 2 0 ) |
                $duration = _1_8
                "i:1" Pick [ _* 4@7 3@6* 2@7* 1@5 ] |
                "i:2" Pick [ (4@0 3@7 2@7 1@5 *) 1@5 1@5 1@5* 1@5 1@3 ] |
                "i:3" Pick [ (5@2 2@3 *) 1@5 1@5 1@5* 1@5 1@9 ] |
                "i:4" Pick [ (6@5 1@10 *) 3@9 2@10 1@10 2@10 3@9 1@10 ] |
                "i:5" Pick [ 4 3 2 1 2@3 1@5*+ ] |
                "i:8" Pick [ (6@5 1@10 *) 3@9 2@10 (2@10 1@9 *) _* ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse pickup bar (bar 0 of Verse)
                "v1:0" Word [ _** _ "还" "记" "得" ] |
                "v2:0" Word [ _** _ "也" "许" "我" ] |

                // Verse 1
                "v1:1" Word [ "年"* "少" "时"*+ _ "的" ] |
                "v1:2" Word [ "梦" "吗"** _ "像" "朵" ] |
                "v1:3" Word [ "永" "远" "不"* "凋"* "零" "的" ] |
                "v1:4" Word [ "花"**+ "陪" "我" ] |
                "v1:5" Word [ "经"* "过" "那" "风"* "吹" "雨" ] |
                "v1:6" Word [ "打"* _ "看" "世"* "事" "无" ] |
                "v1:7" Word [ "常"* _ "看" "沧"* "桑" "变" ] |
                "v1:8" Word [ "化"**+ "那" "些" ] |
                "v1:9" Word [ "为" "爱" "所"* "付" "出" "的"* ] |
                "v1:10" Word [ "代" "价"** _ "是" "永" ] |
                "v1:11" Word [ "远"*+ "都" "难"* "忘" "的" ] |
                "v1:12" Word [ "啊"**+ "所" "有" ] |
                "v1:13" Word [ "真"* "心" "的" "痴"* "心" "的" ] |
                "v1:14" Word [ "话"* _ "永" "在"* "我" "心" ] |
                "v1:15" Word [ "中"* _ "虽" "然" "已" "没" "有" ] |
                "v1:16" Word [ "他"*** ] |
                "v1:17" Word [ _** _* "走"* ] |

                // Verse 2
                "v2:1" Word [ "偶"* "尔"* "还" "是"* "会" ] |
                "v2:2" Word [ "想" "他"** _ "偶" "尔" ] |
                "v2:3" Word [ "难" "免" "会"* "惦"* "记" "着" ] |
                "v2:4" Word [ "他"**+ "就" "当" ] |
                "v2:5" Word [ "他"* "是" "个" "老"* "朋" "友" ] |
                "v2:6" Word [ "啊"* _ "也" "让"* "我" "心" ] |
                "v2:7" Word [ "疼"* _ "也" "让"* "我" "牵" ] |
                "v2:8" Word [ "挂"**+ "只" "是" ] |
                "v2:9" Word [ "我" "心" "中"* "不" "再" "有"* ] |
                "v2:10" Word [ "火" "花"** _ "让" "往" ] |
                "v2:11" Word [ "事"*+ "都" "随"* "风" "去" ] |
                "v2:12" Word [ "吧"**+ "所" "有" ] |
                "v2:14" Word [ "话"* _ "仍" "在"* "我" "心" ] |

                // Chorus (16 bars)
                "c:1" Word [ "吧"**+ _ "走" ] |
                "c:2" Word [ "吧"**+ _ "人" ] |
                "c:3" Word [ "总" "要" "学" "着" "自" "己"* "长" ] |
                "c:4" Word [ "大"**+ "走"* ] |
                "c:5" Word [ "吧"**+ _ "走" ] |
                "c:6" Word [ "吧"**+ "人" "生" ] |
                "c:7" Word [ "难" "免" "经" "历" "苦" "痛" "挣"* ] |
                "c:8" Word [ "扎"**+ "走"* ] |
                "c:9" Word [ "吧"**+ _ "走" ] |
                "c:10" Word [ "吧"**+ _ "为" ] |
                "c:11" Word [ "自" "己" "的" "心" "找" "一"* "个" ] |
                "c:12" Word [ "家"**+ "也" "曾" ] |
                "c:13" Word [ "伤" "心" "流" "泪"*+ _ "也" ] |
                "c:14" Word [ "曾" "黯" "然"*+ "心" "碎" "这" ] |
                "c:15" Word [ "是"** "爱"* "的" "代" ] |
                "c:16" Word [ "价"*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "i:1" | ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ; "i:2" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:3" | ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ; "i:4" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "i:5" | ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ; "i:2" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:3" | ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ; "i:8" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "v1:0" | @ 1 ; "v2:0" | @ 2 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:13" | ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ]
                } {
                    chord [ "Em,A" | ]
                    guitar [ "Em,A" | ]
                    lyrics [ "v1:15" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "v1:16" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "v1:17" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:13" | ]
                } {
                    chord [ "F#m" 1 ]
                    guitar [ "F#m" 1 ]
                    lyrics [ "c:14" | ]
                } {
                    chord [ "Em,A" | ]
                    guitar [ "Em,A" | ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c:16" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus outro
    }
}
