use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 青梅竹马 (Qing Mei Zhu Ma) - 周治平 (Zhou Zhiping)
// Source: Guitar-Books-05.pdf p.34 (book p.27, 1=bE 4/4, 选1=C Capo 3)
// Lang: CN
// Status: playtest
// Tags: ballad, pop, classic
pub fn new_tab() -> Tab {
    tab! {
        "c466b577-d92f-4bc3-9164-f445fdfc8604"
        Meta: C Major 4 _4 74
        Tracks: [
            {chord Chord [
                $duration = _1
                "Am" Chord ( 6: 3- 5 )
                "Em" Chord ( 3: 3- 5 )
                "Fmaj7" Chord ( 4: 3 5 7 )
                "C" Chord ( 1: 3 5 )
                "Gm" Chord ( 5: 3- 5 )
                "Fm" Chord ( 4: 3- 5 )
                "Dm" Chord ( 2: 3- 5 )
                "G" Chord ( 5: 3 5 )
                "F" Chord ( 4: 3 5 )
                $duration = _1_2
                "Dm,G" Chord [ ( 2: 3- 5 ) ( 5: 3 5 ) ] |
                "F,C" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "G,C" Chord [ ( 5: 3 5 ) ( 1: 3 5 ) ] |
                "Am,F" Chord [ ( 6: 3- 5 ) ( 4: 3 5 ) ] |
                "C,G" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                $duration = _1_4
                "C,Em/B,Am" Chord [ ( 1: 3 5 ) ( 3: 3- 5 /5 ) ( 6: 3- 5 * ) ] |
                "G,Am,Em" Chord [ ( 5: 3 5 * ) ( 6: 3- 5 ) ( 3: 3- 5 ) ] |
                "E,Am,G" Chord [ ( 3: 3 5 * ) ( 6: 3- 5 ) ( 5: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard capo: 3
                $duration = _1
                "Am" Shape ( _ 0 2 2 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "Fmaj7" Shape ( _ _ 3 2 1 0 )
                "C" Shape ( _ 3 2 0 1 0 )
                "Gm" Shape ( 0 2 2 0 0 0 ) +3
                "Fm" Shape ( 0 2 2 0 0 0 ) +1
                "Dm" Shape ( _ _ 0 2 3 1 )
                "G" Shape ( 3 2 0 0 0 3 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "o:strum" Pick [ (5 4 3 2 1) ] |
                $duration = _1_2
                "Dm,G"
                    "Dm;1" Shape ( _ _ 0 2 3 1 )
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "F,C"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "C;1" Shape ( _ 3 2 0 1 0 ) |
                "F,G"
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "G,C"
                    "G;3" Shape ( 3 2 0 0 0 3 )
                    "C;2" Shape ( _ 3 2 0 1 0 ) |
                "Am,F"
                    "Am;1" Shape ( _ 0 2 2 1 0 )
                    "F;3" Shape ( 0 2 2 1 0 0 ) +1 |
                "C,G"
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "G;4" Shape ( 3 2 0 0 0 3 ) |
                "C,Em/B,Am"
                    $duration = _1_4
                    "C;4" Shape ( _ 3 2 0 1 0 )
                    "Em/B;1" Shape ( _ 2 2 0 0 0 )
                    $duration = _1_2
                    "Am;2" Shape ( _ 0 2 2 1 0 ) |
                "G,Am,Em"
                    $duration = _1_2
                    "G;5" Shape ( 3 2 0 0 0 3 )
                    $duration = _1_4
                    "Am;3" Shape ( _ 0 2 2 1 0 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "E,Am,G"
                    $duration = _1_2
                    "E;1" Shape ( 0 2 2 1 0 0 )
                    $duration = _1_4
                    "Am;4" Shape ( _ 0 2 2 1 0 )
                    "G;6" Shape ( 3 2 0 0 0 3 ) |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Pickup bar (0.3 "是")
                "p:1" Word [ _** _* _+ "是", ] |

                // Verse 1 (@ 1): 是谁和谁的心刻在树上的痕迹...
                "v1:1" Word [ "谁", "和", "谁" "的"+ "心", "刻"* "在"* ] |
                "v1:2" Word [ "树" "上" "的" "痕" "记"* _+ "是", ] |
                "v1:3" Word [ "谁", "和", "谁" "的"+ "名", "留"* "在"* ] |
                "v1:4" Word [ "墙" "上" "未" "曾" "洗"* "去"* ] |
                "v1:5" Word [ _ "虽", "然", "分", "手", "的" "季", "节", "在" "变"* ] |
                "v1:6" Word [ _ "虽", "然", "离", "别", "的", "理", "由", "在", "变" "但", "那", "些" ] |
                "v1:7" Word [ "青", "梅", "竹", "马", "的", "爱", "情" _** ] |
                "v1:8" Word [ "不", "曾", "忘" "记"**+ ] |
                "v1:9" Word [ _** _* _+ "是", ] |

                // Verse 2 (@ 2): 是谁给谁的信藏在深锁的抽屉...
                "v2:1" Word [ "谁", "给", "谁" "的"+ "信", "藏"* "在"* ] |
                "v2:2" Word [ "深" "锁" "的" "抽" "屉"* _+ "是", ] |
                "v2:3" Word [ "谁", "和", "谁" "的" "身", "影", "留"* "在"* ] |
                "v2:4" Word [ "泛" "黄" "的" "相" "片"* "里"* ] |
                "v2:5" Word [ _ "虽", "然", "情" "侣" "誓", "言", "在" "变"* ] |
                "v2:6" Word [ _ "虽", "然", "说", "谎", "的", "方", "式", "在", "变" "但", "那", "些" ] |
                "v2:7" Word [ "魂", "牵", "梦", "萦", "的", "秘", "密" _** ] |
                "v2:8" Word [ "不", "曾", "忘" "记"** _ "嗯" ] |
                "v2:9" Word [ _** _ "当" "我" "你" ] |

                // Bridge / Pre-Chorus (4 bars)
                "b:1" Word [ "唱", "着", "一", "些", "无", "聊", "的" "歌" "曲" "谈" "着" ] |
                "b:2" Word [ "爱", "与", "不", "爱", "的", "问", "题" _* "幻", "想", "是" ] |
                "b:3" Word [ "林", "黛", "玉" "爱" "着" "贾", "宝", "玉" _ "或", "是", ] |
                "b:4" Word [ "牛", "郎", "织", "女", "约", "在", "七" "夕"** ] |

                // Chorus (9 bars)
                "c:1" Word [ _* "而", "那", "些" "做", "过", "的" "梦"* ] |
                "c:2" Word [ "唱", "过", "的" "歌" "爱", "过", "的"* "人"* ] |
                "c:3" Word [ _ "那", "些", "我" "们" _** ] |
                "c:4" Word [ "天", "真", "的" "以" "为" "永", "远", "不", "会", "结" "束" ] |
                "c:5" Word [ "事"**+ _+ "而", ] |
                "c:6" Word [ "做", "过", "的" "梦"* "唱", "过", "的" "歌"* ] |
                "c:7" Word [ _* "爱", "过", "的" "人"** ] |
                "c:8" Word [ _ "留", "在", "漫", "漫", "长", "夜", "不" "能" "再"* ] |
                "c:9" Word [ "续"*** ] |
            ]}
        ]
        Sections: [
            {intro Pickup [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "p:1" | ] }
            ]}
            {verse Verse [
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ] }
                { chord [ "Fmaj7" 1 ] guitar [ "Fmaj7" 1 ] lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ] }
                { chord [ "Gm" 1 ] guitar [ "Gm" 1 ] lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ] }
                { chord [ "Fm" 1 ] guitar [ "Fm" 1 ] lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ] }
                { chord [ "C,Em/B,Am" | ] guitar [ "C,Em/B,Am" | ] lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ] }
                { chord [ "Dm" 1 ] guitar [ "Dm" 1 ] lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ] }
                { chord [ "Dm,G" | @ 1 ; "G" 1 @ 2 ] guitar [ "Dm,G" | @ 1 ; "G" 1 @ 2 ] lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ] }
            ]}
            {bridge Bridge [
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "b:1" | ] }
                { chord [ "C,Em/B,Am" | ] guitar [ "C,Em/B,Am" | ] lyrics [ "b:2" | ] }
                { chord [ "F,C" | ] guitar [ "F,C" | ] lyrics [ "b:3" | ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "b:4" | ] }
            ]}
            {chorus Chorus [
                { chord [ "G,C" | ] guitar [ "G,C" | ] lyrics [ "c:1" | ] }
                { chord [ "G,Am,Em" | ] guitar [ "G,Am,Em" | ] lyrics [ "c:2" | ] }
                { chord [ "Dm" 1 ] guitar [ "Dm" 1 ] lyrics [ "c:3" | ] }
                { chord [ "Am,F" | ] guitar [ "Am,F" | ] lyrics [ "c:4" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:5" | ] }
                { chord [ "C,G" | ] guitar [ "C,G" | ] lyrics [ "c:6" | ] }
                { chord [ "E,Am,G" | ] guitar [ "E,Am,G" | ] lyrics [ "c:7" | ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "c:8" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ; "o:strum" | ] lyrics [ "c:9" | ] }
            ]}
        ]
        Form: intro verse verse bridge chorus
    }
}
