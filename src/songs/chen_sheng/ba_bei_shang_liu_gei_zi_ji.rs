use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 把悲伤留给自己 (Ba Bei Shang Liu Gei Zi Ji) - 陈升 (Bobby Chen)
// Source: Guitar-Books-08.pdf pp.7-9 (book pp.104-106, 1=D 4/4)
// Lang: CN
// Status: playtest
// Tags: folk, ballad, classic
pub fn new_tab() -> Tab {
    tab! {
        "7f7f6293-b428-44cc-beed-61f95067cfd2"
        Meta: D Major 4 _4 80
        Tracks: [
            {chord Chord [
                $duration = _1
                "D" Chord ( 1: 3 5 )
                "#Fm" Chord ( 3: 3- 5 )
                "Bm" Chord ( 6: 3- 5 )
                "Em" Chord ( 2: 3- 5 )
                "G" Chord ( 4: 3 5 )
                "A" Chord ( 5: 3 5 )
                "Asus4" Chord ( 5: 4 5 )
                $duration = _1_2
                "A,Asus4" Chord [ ( 5: 3 5 ) ( 5: 4 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "D" Shape ( _ _ 0 2 3 2 )
                "#Fm" Shape ( 0 2 2 0 0 0 ) +2
                "Bm" Shape ( _ 0 2 2 1 0 ) +2
                "Em" Shape ( 0 2 2 0 0 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "A" Shape ( _ 0 2 2 2 0 )
                "Asus4" Shape ( _ 0 2 2 3 0 )
                "o:strum" Pick [ (4 3 2 1) ] |
                $duration = _1_2
                "A,Asus4"
                    "A;1" Shape ( _ 0 2 2 2 0 )
                    "Asus4;1" Shape ( _ 0 2 2 3 0 ) |
                $duration = _1_8
                "i:1" Pick [ 4 3 1@0, 1@2, 1@0 3 2 1@0, 1@2, 1@0 ] |
                "i:2" Pick [ 4 3 1@0, 1@2, 1@0 3 2 1 2 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro
                "i:1" Word [ _*** ] |
                "i:2" Word [ _** _ "能" "不" "能" ] |

                // Verse A (@ 1: 让我陪着你走..., @ 2: 可以牵你的手呢...)
                "va1:1" Word [ "让" "我"*+ _ "陪"* "着" ] |
                "va1:2" Word [ "你" "走"*+ _* "既" "然" ] |
                "va1:3" Word [ "你" "说"** "留" "不" "住" ] |
                "va1:4" Word [ "你"** _* "回" "去" ] |
                "va1:5" Word [ "的" "路"*+ _ "有" "些" "黑" ] |
                "va1:6" Word [ "暗"** _* "担" "心" ] |
                "va1:7" Word [ "让" "你"*+ _ "一" "个" "人" ] |
                "va1:8" Word [ "走"** _** ] |

                "va2:1" Word [ "可" "以"*+ _ "牵" "你" "的" ] |
                "va2:2" Word [ "手" "呢"*+ _* "从" "来" ] |
                "va2:3" Word [ "没" "有"** "这" "样" "要" ] |
                "va2:4" Word [ "求"** _* "怕" "你" ] |
                "va2:5" Word [ "难" "过"*+ _ "转" "身" "就" ] |
                "va2:6" Word [ "走"** _* "那" "就" ] |
                "va2:7" Word [ "这" "样"*+ "吧" "我" "会" "了" ] |
                "va2:8" Word [ "解"** _** ] |

                // Verse B (Pass 1 only: 我想是因为我不够温柔...)
                "vb:1" Word [ _** _ "我" "想" "是" ] |
                "vb:2" Word [ "因" "为"*+ _ "我" "不" "够" ] |
                "vb:3" Word [ "温" "柔"*+ _* "不" "能" ] |
                "vb:4" Word [ "分" "担"** "你" "的" "忧" ] |
                "vb:5" Word [ "愁"**+ "如" "果" ] |
                "vb:6" Word [ "这" "样"*+ "说"* "不" "出" ] |
                "vb:7" Word [ "口"** _* "就" "把" ] |
                "vb:8" Word [ "遗" "憾"*+ _ "放" "在" "心" ] |
                "vb:9" Word [ "中"*** ] |

                // Chorus (@ 1 & @ 2)
                "c:1" Word [ _** _ "把" "我" "的" ] |
                "c:2" Word [ "悲"* "伤"** "留" "给" ] |
                "c:3" Word [ "自"* "己"** "你" "的" ] |
                "c:4" Word [ "美" "丽" "让" "你"*+ "带" "走" ] |
                "c:5" Word [ _** _* "从" "此" ] |
                "c:6" Word [ "以" "后"*+ "我" "再" "没" "有" ] |
                "c:7" Word [ _** _* "快" "乐" ] |
                "c:8" Word [ "起" "来"*+ _ "的" "理"* ] |
                "c1:9" Word [ "由"** _ "把" "我" "的" ] |
                "c2:9" Word [ "由"** _ "我" "想" "我" ] |
                "c1:10" Word [ "悲"* "伤"** "留" "给" ] |
                "c2:10" Word [ "可"* "以"** "忍" "住" ] |
                "c1:11" Word [ "自"* "己"*+ _ "你" "的" ] |
                "c2:11" Word [ "悲"* "伤"*+ _ "假" "装" ] |
                "c1:12" Word [ "美" "丽" "让" "你"*+ "带" "走" ] |
                "c2:12" Word [ "生" "命" "中" "没"*+ "有" "你" ] |
                "c1:13" Word [ _** _ "我" "想" "我" ] |
                "c2:13" Word [ _** _* "从" "此" ] |
                "c1:14" Word [ "可" "以"*+ _ "忍" "住" "悲" ] |
                "c2:14" Word [ "以" "后"*+ _ "我" "在" "这" ] |
                "c1:15" Word [ "伤"** _* "可" "不" ] |
                "c2:15" Word [ "里"** _* "日" "夜" ] |
                "c1:16" Word [ "可" "以"*+ _ "你" "也" "会" ] |
                "c2:16" Word [ "等" "待"*+ _ "你" "的" "消" ] |
                "c1:17" Word [ "想"** _* "起" "我" ] |
                "c2:17" Word [ "息"*** ] |
                "c1:18" Word [ _*** ] |
                "c2:18" Word [ _** _ "能" "不" "能" ] |
                "c1:19" Word [ _** _ "是" "不" "是" ] |

                // Outro (让我陪着你走...无论你在天涯海角...可不可以...)
                "o:1" Word [ "让" "我"*+ _ "陪"* "着" ] |
                "o:2" Word [ "你" "走"*+ _* "既" "然" ] |
                "o:3" Word [ "你" "说"** "留" "不" "住" ] |
                "o:4" Word [ "你"** _* "无" "论" ] |
                "o:5" Word [ "你" "在"*+ _ "天" "涯" "海" ] |
                "o:6" Word [ "角"** _* "是" "不" ] |
                "o:7" Word [ "是" "你"*+ _ "偶" "尔" "会" ] |
                "o:8" Word [ "想"** _* "起" "我" ] |
                "o:9" Word [ _*** ] |
                "o:10" Word [ _** _* "可" "不" ] |
                "o:11" Word [ "可" "以"*+ _ "你" "也" "会" ] |
                "o:12" Word [ "想"** _* "起" "我" ] |
                "o:13" Word [ _*** ] |
                "o:14" Word [ _** _* "可" "不" ] |
                "o:15" Word [ "可"* "以"**+ ] |
                "o:16" Word [ _** _* "可" "不" ] |
                "o:17" Word [ "可"* "以"**+ ] |
                "o:18" Word [ _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "D" 1 ] guitar [ "D" 1 "i:1" | ] lyrics [ "i:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 "i:2" | ] lyrics [ "i:2" | ] }
            ]}
            {verse_a VerseA [
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "va1:1" | @ 1 ; "va2:1" | @ 2 ] }
                { chord [ "#Fm" 1 ] guitar [ "#Fm" 1 ] lyrics [ "va1:2" | @ 1 ; "va2:2" | @ 2 ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "va1:3" | @ 1 ; "va2:3" | @ 2 ] }
                { chord [ "#Fm" 1 ] guitar [ "#Fm" 1 ] lyrics [ "va1:4" | @ 1 ; "va2:4" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "va1:5" | @ 1 ; "va2:5" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "va1:6" | @ 1 ; "va2:6" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "va1:7" | @ 1 ; "va2:7" | @ 2 ] }
                { chord [ "A" 1 ] guitar [ "A" 1 ] lyrics [ "va1:8" | @ 1 ; "va2:8" | @ 2 ] }
            ]}
            {verse_b VerseB [
                { chord [ "A" 1 ] guitar [ "A" 1 ] lyrics [ "vb:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "vb:2" | ] }
                { chord [ "#Fm" 1 ] guitar [ "#Fm" 1 ] lyrics [ "vb:3" | ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "vb:4" | ] }
                { chord [ "#Fm" 1 ] guitar [ "#Fm" 1 ] lyrics [ "vb:5" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "vb:6" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "vb:7" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "vb:8" | ] }
                { chord [ "A" 1 ] guitar [ "A" 1 ] lyrics [ "vb:9" | ] }
            ]}
            {chorus Chorus [
                { chord [ "Asus4" 1 ] guitar [ "Asus4" 1 ] lyrics [ "c:1" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c:2" | ] }
                { chord [ "#Fm" 1 ] guitar [ "#Fm" 1 ] lyrics [ "c:3" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c:4" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:5" | ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "c:6" | ] }
                { chord [ "#Fm" 1 ] guitar [ "#Fm" 1 ] lyrics [ "c:7" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c:8" | ] }
                { chord [ "A,Asus4" | ] guitar [ "A,Asus4" | ] lyrics [ "c1:9" | @ 1 ; "c2:9" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c1:10" | @ 1 ; "c2:10" | @ 2 ] }
                { chord [ "#Fm" 1 ] guitar [ "#Fm" 1 ] lyrics [ "c1:11" | @ 1 ; "c2:11" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c1:12" | @ 1 ; "c2:12" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c1:13" | @ 1 ; "c2:13" | @ 2 ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "c1:14" | @ 1 ; "c2:14" | @ 2 ] }
                { chord [ "#Fm" 1 ] guitar [ "#Fm" 1 ] lyrics [ "c1:15" | @ 1 ; "c2:15" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c1:16" | @ 1 ; "c2:16" | @ 2 ] }
                { chord [ "A" 1 ] guitar [ "A" 1 ] lyrics [ "c1:17" | @ 1 ; "c2:17" | @ 2 ] }
                { chord [ "D" 1 @ 1 ; "Asus4" 1 @ 2 ] guitar [ "D" 1 "i:1" | @ 1 ; "Asus4" 1 @ 2 ] lyrics [ "c1:18" | @ 1 ; "c2:18" | @ 2 ] }
                { chord [ "D" 1 @ 1 ] guitar [ "D" 1 "i:2" | @ 1 ] lyrics [ "c1:19" | @ 1 ] }
            ]}
            {outro Outro [
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "o:1" | ] }
                { chord [ "#Fm" 1 ] guitar [ "#Fm" 1 ] lyrics [ "o:2" | ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "o:3" | ] }
                { chord [ "#Fm" 1 ] guitar [ "#Fm" 1 ] lyrics [ "o:4" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "o:5" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "o:6" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "o:7" | ] }
                { chord [ "A" 1 ] guitar [ "A" 1 ] lyrics [ "o:8" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "o:9" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "o:10" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "o:11" | ] }
                { chord [ "A" 1 ] guitar [ "A" 1 ] lyrics [ "o:12" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "o:13" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "o:14" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "o:15" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "o:16" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "o:17" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 "o:strum" | ] lyrics [ "o:18" | ] }
            ]}
        ]
        Form: intro verse_a verse_b chorus verse_a chorus outro
    }
}
