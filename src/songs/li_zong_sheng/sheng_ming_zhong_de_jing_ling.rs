use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 生命中的精灵 (Sheng Ming Zhong De Jing Ling) - 李宗盛 (Jonathan Lee)
// Source: Guitar-Books-07.pdf pp.72-74 (pp.24-26, 1=G/Em 4/4)
// Lang: CN
// Status: playtest
// Tags: folk, rock, classic
pub fn new_tab() -> Tab {
    tab! {
        "ee298f55-563c-4278-846e-dd901d31df96"
        Meta: E Minor 4 _4 82
        Tracks: [
            {chord Chord [
                $duration = _1
                "Em" Chord ( 6: 3- 5 )
                "G" Chord ( 1: 3 5 )
                "D" Chord ( 5: 3 5 )
                "C" Chord ( 4: 3 5 )
                "D6" Chord ( 5: 3 5 6 )
                "Esus4" Chord ( 6: 4 5 )
                $duration = _1_2
                "G,D" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "C,D" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "C,G" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Em" Shape ( 0 2 2 0 0 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "D" Shape ( _ _ 0 2 3 2 )
                "C" Shape ( _ 3 2 0 1 0 )
                "D6" Shape ( _ _ 0 2 0 2 )
                "Esus4" Shape ( 0 2 2 2 0 0 )
                $duration = _1_2
                "G,D"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                "C,D"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "D;2" Shape ( _ _ 0 2 3 2 ) |
                "C,G"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |

                // Signature Intro & Outro Em fingerpicking riff (pp.72, 74)
                $duration = _1_8
                "i:em1" Pick [ (6 4@0 ,) 4@2, 2 3 2 4 2@3, 2@2, 3 2 ] |
                "i:em3" Pick [ (6 4@0 ,) 4@2, 2 4 2@3, 2@2, 2@3 1@0 2@0 4 ] |
                "i:em4" Pick [ 6 4 2 3 2 4 3 2 ] |
                "o:d6" Pick [ 4@0 1@2 4@0 2@0 4@0 1@2 4@0 2@0 ] |
                "o:esus4" Pick [ 5@2 1@0 4@2 2@0 5@2 1@0 4@2 2@0 ] |
                $duration = _1
                "o:strum" Pick [ (6 5 4 3 2 1) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1 & 3 (@ 1 3): 你是我生命中的精灵...
                "v1:1" Word [ _ "你", "是", "我" _ "生"+ "命", "中"+ "的", ] |
                "v1:2" Word [ "精"* "灵"**+ ] |
                "v1:3" Word [ _* "你", "知", "道" "我"+ "所", "有" "的" ] |
                "v1:4" Word [ "心" "情"*+ _** ] |
                "v1:5" Word [ _, "是", "你" "将", "我", _ _+ "从", "梦", "中", "叫" ] |
                "v1:6" Word [ "醒"*** ] |
                "v1:7" Word [ _* "再"+ "一", "次"* _* ] |
                "v1:8" Word [ _* "再"+ "一", "次", "给", "我", "开", "放" "的" ] |
                "v1:9" Word [ "心" "灵"*+ _* _, "关", "于" ] |
                "v3:9" Word [ "心" "灵"*+ _** ] |

                // Verse 2 (@ 2): 我所有目光的焦点...
                "v2:1" Word [ _ "我", "所", "有" _ "目"+ "光", "的"* ] |
                "v2:2" Word [ "焦"* "点"**+ ] |
                "v2:3" Word [ _* "在", "你", "额" "头"+ "的", "眼" "角" ] |
                "v2:4" Word [ "浮" "现"*+ _** ] |
                "v2:5" Word [ _, "它", "影" "影", "约", "约" _, "它", "若" "隐" "若" ] |
                "v2:6" Word [ "现"*** ] |
                "v2:7" Word [ _* "衬"+ "托", "你"* _* ] |
                "v2:8" Word [ _* "衬"+ "托", "你"* "腼" "腆", "的", ] |
                "v2:9" Word [ "容" "颜"*+ _* _, "关", "于" ] |

                // Chorus (@ 1 2 3): 爱情的路，我们也都曾经走过...
                "c:1" Word [ "爱"* "情"+ "的", "路"* _, "我", "们" ] |
                "c:2" Word [ "也" "都" "曾"+ "经", "走" "过" _, "关", "于" ] |
                "c:3" Word [ "爱"* "情"+ "的", "歌"* _, "我", "们", "也", ] |
                "c:4" Word [ "听"+ "得", "太"* "多"* _, "关", "于" ] |
                "c:5" Word [ "我"* "们"+ "的", "事"* _, "他", "们", "也", ] |
                "c:6" Word [ "统"+ "统", "都" "猜" "错"* _, "关", "于" ] |
                "c:7" Word [ "心", "中", "的", "话", _* _** ] |
                "c:8" Word [ "心", "中", "的", "话", _* _* _, "只", "对", "你", ] |
                "c:9" Word [ "一", "个", "人", "说", _* _** ] |
                "c2:9" Word [ "一", "个", "人", "说", _* _* _, "关", "于" ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:em1" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:em1" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:em3" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:em4" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:em1" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:em1" | ] }
            ]}
            {verse Verse [
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:1" | @ 1 3 ; "v2:1" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:2" | @ 1 3 ; "v2:2" | @ 2 ] }
                { chord [ "G,D" | ] guitar [ "G,D" | ] lyrics [ "v1:3" | @ 1 3 ; "v2:3" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:4" | @ 1 3 ; "v2:4" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:5" | @ 1 3 ; "v2:5" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:6" | @ 1 3 ; "v2:6" | @ 2 ] }
                { chord [ "G,D" | ] guitar [ "G,D" | ] lyrics [ "v1:7" | @ 1 3 ; "v2:7" | @ 2 ] }
                { chord [ "C,D" | ] guitar [ "C,D" | ] lyrics [ "v1:8" | @ 1 3 ; "v2:8" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ; "v3:9" | @ 3 ] }
            ]}
            {chorus Chorus [
                { chord [ "G,D" | ] guitar [ "G,D" | ] lyrics [ "c:1" | ] }
                { chord [ "C,G" | ] guitar [ "C,G" | ] lyrics [ "c:2" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:3" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c:4" | ] }
                { chord [ "C,G" | ] guitar [ "C,G" | ] lyrics [ "c:5" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c:6" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:7" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c:8" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c:9" | @ 1 3 ; "c2:9" | @ 2 ] }
            ]}
            {outro Outro [
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:em1" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:em1" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:em3" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:em4" | ] }
                { chord [ "D6" 1 ] guitar [ "D6" 1 "o:d6" | ] }
                { chord [ "Esus4" 1 ] guitar [ "Esus4" 1 "o:esus4" | ] }
                { chord [ "Esus4" 1 ] guitar [ "Esus4" 1 "o:strum" | ] }
            ]}
        ]
        Form: intro verse chorus verse chorus chorus verse outro
    }
}
