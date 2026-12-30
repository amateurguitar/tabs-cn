use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 不再让你孤单 (Bu Zai Rang Ni Gu Dan) - 陈升 (Bobby Chen)
// Source: haijt.com/pu/look/569 (民谣吉他经典歌曲弹唱谱集 / 17吉他, 1=C 4/4); lyrics cross-checked with Guitar-Books-07.pdf p.92
// Lang: CN
// Status: playtest
// Tags: folk, ballad, classic
pub fn new_tab() -> Tab {
    tab! {
        "4d08d347-9509-463f-aa35-3030af0e0b19"
        Meta: C Major 4 _4 88
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "Cadd11" Chord ( 1: 3 4 5 )
                "Am" Chord ( 6: 3- 5 )
                "F" Chord ( 4: 3 5 )
                "G" Chord ( 5: 3 5 )
                "Dm7" Chord ( 2: 3- 5 7- )
                $duration = _1_2
                "C,Cadd11" Chord [ ( 1: 3 5 ) ( 1: 3 4 5 ) ] |
                "C,Em/B" Chord [ ( 1: 3 5 ) ( 3: 3- 5 /5 ) ] |
                "C,E" Chord [ ( 1: 3 5 ) ( 3: 3 5 ) ] |
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "C,G" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "C,Em" Chord [ ( 1: 3 5 ) ( 3: 3- 5 ) ] |
                "C/G,Cadd11" Chord [ ( 1: 3 5 /5 ) ( 1: 3 4 5 ) ] |
                $duration = _1_4
                "C,G/B,Am,Am7/G" Chord [ ( 1: 3 5 ) ( 5: 3 5 /3 ) ( 6: 3- 5 ) ( 6: 3- 5 7- /7- ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "Cadd11" Shape ( _ 3 3 0 1 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "G" Shape ( 3 2 0 0 0 3 )
                "Dm7" Shape ( _ _ 0 2 1 1 )
                "o:strum" Pick [ (5 4 3 2 1) ] |
                $duration = _1_2
                "C,Cadd11"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "Cadd11;1" Shape ( _ 3 3 0 1 0 ) |
                "C,Em/B"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "Em/B;2" Shape ( _ 2 2 0 0 0 ) |
                "C,E"
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "E;3" Shape ( 0 2 2 1 0 0 ) |
                "F,G"
                    "F;4" Shape ( 0 2 2 1 0 0 ) +1
                    "G;4" Shape ( 3 2 0 0 0 3 ) |
                "C,G"
                    "C;5" Shape ( _ 3 2 0 1 0 )
                    "G;5" Shape ( 3 2 0 0 0 3 ) |
                "C,Em"
                    "C;6" Shape ( _ 3 2 0 1 0 )
                    "Em;6" Shape ( 0 2 2 0 0 0 ) |
                "C/G,Cadd11"
                    "C/G;7" Shape ( 3 3 2 0 1 0 )
                    "Cadd11;7" Shape ( _ 3 3 0 1 0 ) |
                $duration = _1_4
                "C,G/B,Am,Am7/G"
                    "C;8" Shape ( _ 3 2 0 1 0 )
                    "G/B;8" Shape ( _ 2 0 0 0 3 )
                    "Am;8" Shape ( _ 0 2 2 1 0 )
                    "Am7/G;8" Shape ( 3 0 2 0 1 0 ) |
                $duration = _1_8
                "i:arp" Pick [ 5 4, 3, 2 1 5 4, 3, 2 1 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro
                "i:1" Word [ _*** ] |
                "i:2" Word [ _*** ] |

                // Verse 1 (@ 1): 让我轻轻的吻着你的脸...
                "v1:1" Word [ _ "让", "我", "轻", "轻", "的", "吻", "着", "你"+ "的"* ] |
                "v1:2" Word [ "脸"*** ] |
                "v1:3" Word [ _* "擦", "干", "你", "伤", "心" "的" "眼" "泪" ] |
                "v1:4" Word [ _*** ] |
                "v1:5" Word [ _, "让", "你", "知", "道", "在", "孤", "单", "的" "时" "候"* ] |
                "v1:6" Word [ "还"* "有"* "一"* "个"* ] |
                "v1:7" Word [ "我"**+ "陪", "着", "你" ] |
                "v1:8" Word [ _*** ] |
                "v1:9" Word [ _, "让", "我", "轻", "轻", "的", "对", "着", "你"* "歌"* ] |
                "v1:10" Word [ "唱"*** ] |
                "v1:11" Word [ _, "像", "是", "吹", "在"* "草" "原"* "上" ] |
                "v1:12" Word [ "的"** "风"** ] |
                "v1:13" Word [ _, "只", "想", "静", "静", "听", "你"* "呼" "吸"* ] |
                "v1:14" Word [ "紧"* "紧"* "拥"* "抱"* ] |
                "v1:15" Word [ "你"**+ "到", "天", "明" ] |
                "v1:16" Word [ _*** ] |

                // Verse 2 (@ 2): 我从遥远的地方来看你...
                "v2:1" Word [ _, "我", "从", "遥", "远", "的", "地", "方", "来"* "看"* ] |
                "v2:2" Word [ "你"*** ] |
                "v2:3" Word [ _, "要", "说", "许", "多", "的", "故", "事", "给" "你" "听"* ] |
                "v2:4" Word [ _*** ] |
                "v2:5" Word [ _, "我", "最", "喜", "欢", "看"+ "你" "胡" "乱"* ] |
                "v2:6" Word [ "说"* "话"* "的"* "模"* ] |
                "v2:7" Word [ "样"**+ "逗", "我", "笑" ] |
                "v2:8" Word [ _*** ] |
                "v2:9" Word [ _, "尽", "管", "有", "天", "我"+ "们" "会" "变"* ] |
                "v2:10" Word [ "老"*** ] |
                "v2:11" Word [ _ "老", "得"+ "可", "能", "都" "模" "糊" "了" ] |
                "v2:12" Word [ "眼"** "睛"** ] |
                "v2:13" Word [ _, "但", "是", "我", "要", "写"+ "出" "人" "间"* ] |
                "v2:14" Word [ "最"* "美"* "丽"* "的"* ] |
                "v2:15" Word [ "歌"**+ "送" "给" ] |
                "v2:16" Word [ "你"*** ] |

                // Chorus (@ 1: 陪着你, @ 2: 对你说我爱你 + turnaround)
                "c:1" Word [ "路"** "遥"** ] |
                "c:2" Word [ "远"*** ] |
                "c:3" Word [ "我"*+ "们" "一"*+ "起" ] |
                "c:4" Word [ "走"*** ] |
                "c:5" Word [ _, "我", "要", "飞", "翔", "在"+ "你" "每" "个"* ] |
                "c:6" Word [ "彩"* "色"* "的"* "梦"* ] |
                "c1:7" Word [ "中"**+ "陪", "着", "你" ] |
                "c2:7" Word [ "中"**+ "对", "你", "说" ] |
                "c1:8" Word [ _*** ] |
                "c2:8" Word [ _** _* "我", "爱"+ ] |
                "c2:9" Word [ "你"*** ] |
                "c2:10" Word [ _*** ] |

                // Bridge (喔... / 我不再让你孤单..., repeated x2)
                "b:1" Word [ "喔"**+ "喔"* ] |
                "b:2" Word [ "喔"*** ] |
                "b:3" Word [ "喔"*** ] |
                "b:4" Word [ _*** ] |
                "b:5" Word [ "我" "不" "再" "让" "你"*+ "孤" ] |
                "b:6" Word [ "单"**+ _, "我", "的" ] |
                "b1:7" Word [ "风" "霜"*+ "你" "的" "单"* ] |
                "b2:7" Word [ "疯" "狂"*+ "你" "的" "天"* ] |
                "b1:8" Word [ "纯"*** ] |
                "b2:8" Word [ "真"*** ] |
                "b:9" Word [ "我" "不" "再" "让" "你"*+ "孤" ] |
                "b:10" Word [ "单"**+ _, "一", "起" ] |
                "b:11" Word [ "走" "到"*+ "地" "老" "天"* ] |
                "b:12" Word [ "荒"*** ] |
                "b:13" Word [ _*** ] |

                // Outro (路遥远 路遥远 喔 我不再让你孤单)
                "o:1" Word [ "路"** "遥"** ] |
                "o:2" Word [ "远"*** ] |
                "o:3" Word [ "路"** "遥"** ] |
                "o:4" Word [ "远"*** ] |
                "o:5" Word [ "喔"**+ "喔"* ] |
                "o:6" Word [ "喔"*** ] |
                "o:7" Word [ "喔"**+ _ "我" ] |
                "o:8" Word [ "不" "再" "让" "你"*+ _* ] |
                "o:9" Word [ "孤"** "单"** ] |
                "o:10" Word [ _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | "i:arp" | ] lyrics [ "i:1" | ] }
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | "i:arp" | ] lyrics [ "i:2" | ] }
            ]}
            {verse Verse [
                { chord [ "C,Em/B" | @ 1 ; "C,E" | @ 2 ] guitar [ "C,Em/B" | @ 1 ; "C,E" | @ 2 ] lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ] }
                { chord [ "C,Cadd11" | @ 1 ; "C,G" | @ 2 ] guitar [ "C,Cadd11" | @ 1 ; "C,G" | @ 2 ] lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ] }
                { chord [ "C,G/B,Am,Am7/G" | ] guitar [ "C,G/B,Am,Am7/G" | ] lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ] }
                { chord [ "C,E" | @ 1 ; "C,G" | @ 2 ] guitar [ "C,E" | @ 1 ; "C,G" | @ 2 ] lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ] }
                { chord [ "C,G" | @ 1 ; "C,Cadd11" | @ 2 ] guitar [ "C,G" | @ 1 ; "C,Cadd11" | @ 2 ] lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ] }
                { chord [ "C,G" | ] guitar [ "C,G" | ] lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ] }
                { chord [ "C,G/B,Am,Am7/G" | ] guitar [ "C,G/B,Am,Am7/G" | ] lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ] }
            ]}
            {chorus Chorus [
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "c:1" | ] }
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | ] lyrics [ "c:2" | ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "c:3" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:4" | ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "c:5" | ] }
                { chord [ "C,G/B,Am,Am7/G" | ] guitar [ "C,G/B,Am,Am7/G" | ] lyrics [ "c:6" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "c1:7" | @ 1 ; "c2:7" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ] }
                { chord [ "C,Cadd11" | @ 2 ] guitar [ "C,Cadd11" | @ 2 ] lyrics [ "c2:9" | @ 2 ] }
                { chord [ "C,Cadd11" | @ 2 ] guitar [ "C,Cadd11" | @ 2 ] lyrics [ "c2:10" | @ 2 ] }
            ]}
            {bridge Bridge [
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | ] lyrics [ "b:1" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "b:2" | ] }
                { chord [ "Cadd11" 1 ] guitar [ "Cadd11" 1 ] lyrics [ "b:3" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "b:4" | ] }
                { chord [ "C,Em" | ] guitar [ "C,Em" | ] lyrics [ "b:5" | ] }
                { chord [ "Dm7" 1 ] guitar [ "Dm7" 1 ] lyrics [ "b:6" | ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "b1:7" | @ 1 ; "b2:7" | @ 2 ] }
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | ] lyrics [ "b1:8" | @ 1 ; "b2:8" | @ 2 ] }
                { chord [ "C,Em" | ] guitar [ "C,Em" | ] lyrics [ "b:9" | ] }
                { chord [ "Dm7" 1 ] guitar [ "Dm7" 1 ] lyrics [ "b:10" | ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "b:11" | ] }
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | ] lyrics [ "b:12" | ] }
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | ] lyrics [ "b:13" | ] }
            ]}
            {outro Outro [
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "o:1" | ] }
                { chord [ "C/G,Cadd11" | ] guitar [ "C/G,Cadd11" | ] lyrics [ "o:2" | ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "o:3" | ] }
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | ] lyrics [ "o:4" | ] }
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | ] lyrics [ "o:5" | ] }
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | ] lyrics [ "o:6" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "o:7" | ] }
                { chord [ "C,Cadd11" | ] guitar [ "C,Cadd11" | ] lyrics [ "o:8" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "o:9" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 "o:strum" | ] lyrics [ "o:10" | ] }
            ]}
        ]
        Form: intro verse chorus verse chorus bridge bridge outro
    }
}
