use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 那一场风花雪月的事 (Na Yi Chang Feng Hua Xue Yue De Shi) - 周治平 (Zhou Zhiping)
// Source: Guitar-Books-05.pdf p.37 (book p.30, 1=G 4/4, 张学民编配)
// Lang: CN
// Status: playtest
// Tags: ballad, pop, classic
pub fn new_tab() -> Tab {
    tab! {
        "6e6b2df7-85bf-4d76-a3da-fd873ba94833"
        Meta: E Minor 4 _4 68
        Tracks: [
            {chord Chord [
                $duration = _1
                "Am" Chord ( 2: 3- 5 )
                "Em" Chord ( 6: 3- 5 )
                "D" Chord ( 5: 3 5 )
                "C" Chord ( 4: 3 5 )
                "B7" Chord ( 3: 3 5 7- )
                $duration = _1_2
                "Em,D" Chord [ ( 6: 3- 5 ) ( 5: 3 5 ) ] |
                "C,B7" Chord [ ( 4: 3 5 ) ( 3: 3 5 7- ) ] |
                "G,Bm" Chord [ ( 1: 3 5 ) ( 3: 3- 5 ) ] |
                "C,G" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                "G,B7" Chord [ ( 1: 3 5 ) ( 3: 3 5 7- ) ] |
                $duration = _1_4
                "Cmaj7,D9,Em" Chord [ ( 4: 3 5 7 ) ( 5: 3 5 9 ) ( 6: 3- 5 * ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Am" Shape ( _ 0 2 2 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                "C" Shape ( _ 3 2 0 1 0 )
                "B7" Shape ( _ 2 1 2 0 2 )
                $duration = _1_2
                "Em,D"
                    "Em;1" Shape ( 0 2 2 0 0 0 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                "C,B7"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "B7;1" Shape ( _ 2 1 2 0 2 ) |
                "G,Bm"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "Bm;1" Shape ( _ 0 2 2 1 0 ) +2 |
                "C,G"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "G,B7"
                    "G;3" Shape ( 3 2 0 0 0 3 )
                    "B7;2" Shape ( _ 2 1 2 0 2 ) |
                "Cmaj7,D9,Em"
                    $duration = _1_4
                    "Cmaj7;1" Shape ( _ 3 2 0 0 0 )
                    "D9;1" Shape ( _ _ 0 2 1 0 )
                    $duration = _1_2
                    "Em;2" Shape ( 0 2 2 0 0 0 ) |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1 (@ 1)
                "v1:1" Word [ "月" "光" "与"* "星"* "光"* ] |
                "v1:2" Word [ "玫", "瑰", "花" "瓣", "和", "雨" "丝"** ] |
                "v1:3" Word [ "温" "柔" "的"* "誓"* "言"* ] |
                "v1:4" Word [ "美", "梦", "和" "缠", "绵", "的" "诗"* _ "那", "是", ] |
                "v1:5" Word [ "前" "生" _ "来", "世", "世"* _ "都", "是", ] |
                "v1:6" Word [ "动" "人" "的" "故" "事"** ] |
                "v1:7" Word [ "遥", "远", "的" "明" "天" "未", "知", "的" "世" "界" ] |
                "v1:8" Word [ "究", "竟", "是" "怎" "么" "样"** ] |

                // Verse 2 (@ 2)
                "v2:1" Word [ "寂" "寞" "与"* "影"* "子"* ] |
                "v2:2" Word [ "风", "雨", "呼" "喊", "的", "名" "字"** ] |
                "v2:3" Word [ "忧" "伤" "的"* "声"* "调"* ] |
                "v2:4" Word [ "诉", "说", "陈" "年", "的", "往" "事"* _ "所", "谓", ] |
                "v2:5" Word [ "山" "盟" _ "海", "誓", "誓"* _ "只", "是", ] |
                "v2:6" Word [ "年" "少" "无"* "知"** ] |
                "v2:7" Word [ "告", "别", "的" "昨" "天" "远", "去", "的" "欢" "颜" ] |
                "v2:8" Word [ "究" "竟" "是"* "怎"* "么"* ] |
                "v2:9" Word [ "样"**+ "那", "一", "场" ] |

                // Chorus 1 (@ 1)
                "c1:1" Word [ "风"* "花"* "雪"*+ "月" ] |
                "c1:2" Word [ "的"* "事"** "有", "没", "有" ] |
                "c1:3" Word [ "机"* "会"** "重"* ] |
                "c1:4" Word [ "来" "一" "次"** "飘", "荡", "在" ] |
                "c1:5" Word [ "春"* "去"* "秋"* "来"* ] |
                "c1:6" Word [ "的"* "日" "子" "里"* "是"* ] |
                "c1:7" Word [ "苦" "苦" "隐" "藏" "的"* "心"* ] |
                "c1:8" Word [ "事"**+ "那", "一", "场" ] |

                // Chorus 2 (@ 2)
                "c2:1" Word [ "风"* "花"* "雪"*+ "月" ] |
                "c2:2" Word [ "的"* "事"** "既", "然", "会" ] |
                "c2:3" Word [ "结"* "束"* "又"* "何"* ] |
                "c2:4" Word [ "必" "开" "始"** "那", "曾", "经" ] |
                "c2:5" Word [ "疯"* "狂"* "痴"* "情"* ] |
                "c2:6" Word [ "的"* "我" "和" "你"* "坐"* ] |
                "c2:7" Word [ "爱" "情" "的" "两" "岸"* "看"* ] |
                "c2:8" Word [ "青" "春" "的" "流" "逝"** ] |
            ]}
        ]
        Sections: [
            {verse Verse [
                {
                    chord [ "Em,D" | ]
                    guitar [ "Em,D" | ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                }
                {
                    chord [ "Cmaj7,D9,Em" | ]
                    guitar [ "Cmaj7,D9,Em" | ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                }
                {
                    chord [ "Em,D" | ]
                    guitar [ "Em,D" | ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                }
                {
                    chord [ "C,B7" | ]
                    guitar [ "C,B7" | ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                }
                {
                    chord [ "G,Bm" | ]
                    guitar [ "G,Bm" | ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                }
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                }
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                }
                {
                    chord [ "B7" 1 @ 1 ]
                    guitar [ "B7" 1 @ 1 ]
                    lyrics [ "v1:8" | @ 1 ]
                }
                {
                    chord [ "B7" 1 @ 2 ]
                    guitar [ "B7" 1 @ 2 ]
                    lyrics [ "v2:8" | @ 2 ]
                }
                {
                    chord [ "B7" 1 @ 2 ]
                    guitar [ "B7" 1 @ 2 ]
                    lyrics [ "v2:9" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c1:1" | @ 1 ; "c2:1" | @ 2 ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c1:2" | @ 1 ; "c2:2" | @ 2 ]
                }
                {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ]
                }
                {
                    chord [ "G,B7" | ]
                    guitar [ "G,B7" | ]
                    lyrics [ "c1:4" | @ 1 ; "c2:4" | @ 2 ]
                }
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c1:5" | @ 1 ; "c2:5" | @ 2 ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c1:6" | @ 1 ; "c2:6" | @ 2 ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c1:7" | @ 1 ; "c2:7" | @ 2 ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ]
                }
            ]}
        ]
        Form: verse verse chorus chorus
    }
}
