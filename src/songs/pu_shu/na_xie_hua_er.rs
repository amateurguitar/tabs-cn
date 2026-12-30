use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 那些花儿 (Na Xie Hua Er) - 朴树 (Pu Shu)
// Source: Guitar-Books-01.pdf pp.71-74 (民谣吉他世纪经典 pp.106-109, 1=G 4/4)
// Lang: CN
// Status: playtest
// Tags: folk, ballad, classic
pub fn new_tab() -> Tab {
    tab! {
        "ca623fe0-1f43-4547-936b-e5b08ab97529"
        Meta: G Major 4 _4 88
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "D/#F" Chord ( 5: 3 5 /3 )
                "C" Chord ( 4: 3 5 )
                "Em" Chord ( 6: 3- 5 )
                "Bm7" Chord ( 3: 3- 5 7- )
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "G" Shape ( 3 2 0 0 0 3 )
                "D/#F" Shape ( 2 0 0 2 3 2 )
                "C" Shape ( _ 3 2 0 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "Bm7" Shape ( _ 0 2 0 1 0 ) +2
                "o:strum" Pick [ (6 5 4 3 2 1) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1 (@ 1): 那片笑声让我想起我的那些花...
                "v1:1" Word [ "那"* "片" "笑"* "声"*+ ] |
                "v1:2" Word [ "让"* "我" "想"* "起"*+ ] |
                "v1:3" Word [ "我"* "的" "那"* "些"* "花" ] |
                "v1:4" Word [ _*** ] |
                "v1:5" Word [ "在"* "我" "生"* "命"* "每" ] |
                "v1:6" Word [ _ "个"* "角"* "落"*+ ] |
                "v1:7" Word [ "静"* "静" "为"* "我"* "开" ] |
                "v1:8" Word [ _ "着"** _ _* ] |
                "v1:9" Word [ "我"* "曾" "以"* "为"*+ ] |
                "v1:10" Word [ "我"* "会" "永"* "远"*+ ] |
                "v1:11" Word [ "守"* "在" "她"* "身"* "旁" ] |
                "v1:12" Word [ _*** ] |
                "v1:13" Word [ "今"* "天" "我"* "们"*+ ] |
                "v1:14" Word [ "已"* "经" "离"* "去"*+ ] |
                "v1:15" Word [ "在"* "人" "海"* "茫"* "茫" ] |
                "v1:16" Word [ _** _* "她"* ] |

                // Verse 2 (@ 2): 有些故事还没讲完那就算了吧...
                "v2:1" Word [ "有"* "些" "故"* "事"*+ ] |
                "v2:2" Word [ "还"* "没" "讲"* "完"*+ ] |
                "v2:3" Word [ "那"* "就" "算"* "了"* "吧" ] |
                "v2:4" Word [ _*** ] |
                "v2:5" Word [ "那"* "些" "心"* "情"* "在" ] |
                "v2:6" Word [ _ "岁"* "月"* "中"*+ ] |
                "v2:7" Word [ "已"* "经" "难"* "辨"* "真" ] |
                "v2:8" Word [ _ "假"** _ _* ] |
                "v2:9" Word [ "如"* "今" "这"* "里"*+ ] |
                "v2:10" Word [ "荒"* "草" "丛"* "生"*+ ] |
                "v2:11" Word [ "没"* "有" "了"* "鲜"* "花" ] |
                "v2:12" Word [ _*** ] |
                "v2:13" Word [ "好"* "在" "曾"* "经"*+ ] |
                "v2:14" Word [ "拥"* "有" "你"* "们" "的"* ] |
                "v2:15" Word [ "春"* "秋" "和"* "冬"* "夏" ] |
                "v2:16" Word [ _** _* "她"* ] |

                // Chorus (@ 1 2) & Outro Chorus (@ 3)
                "c:1" Word [ "们"* "都" "老"* "了"* "吧" ] |
                "c:2" Word [ _** _* "她"* ] |
                "c:3" Word [ "们"* "在" "哪"* "里"* "呀" ] |
                "c3:3" Word [ "们"* "还" "在"* "开"* "吗" ] |
                "c:4" Word [ _*** ] |
                "c:5" Word [ "幸"* "运" "的"* "是"* "我" ] |
                "c3:5" Word [ "我"* "们" "就"* "这"* "样" ] |
                "c:6" Word [ _** _* _ "曾" ] |
                "c3:6" Word [ _*** ] |
                "c:7" Word [ "陪"* "她" "们"* "开"* "放" ] |
                "c3:7" Word [ "各"* "自" "奔"* "天"*+ ] |
                "c:8" Word [ _*** ] |
                "c3:8" Word [ "涯"*** ] |

                // Bridge (啦...): @ 1 ends 散落在天涯 + 嘟, @ 2 ends 插在了天涯 + 她
                "b:1" Word [ "啦"**+ _ "啦" ] |
                "b:2" Word [ "啦"*** ] |
                "b:3" Word [ "啦"** "想"* "她"* ] |
                "b:4" Word [ _*** ] |
                "b:5" Word [ "啦"*** ] |
                "b:6" Word [ "啦"*** ] |
                "b:7" Word [ "她"* "还" "在"* "开"* "吗" ] |
                "b:8" Word [ _*** ] |
                "b:9" Word [ "啦"**+ _ "啦" ] |
                "b:10" Word [ "啦"*** ] |
                "b:11" Word [ "啦"** "去"* "呀"* ] |
                "b:12" Word [ _*** ] |
                "b:13" Word [ "她"* "们" "已"* "经"*+ ] |
                "b:14" Word [ "被"* "风" "带"* "走"*+ ] |
                "b1:15" Word [ "散"* "落" "在"* "天"* "涯" ] |
                "b2:15" Word [ "插"* "在" "了"* "天"* "涯" ] |
                "b1:16" Word [ _** _* "嘟"* ] |
                "b2:16" Word [ _** _* "她"* ] |

                // Interlude (嘟......)
                "int:1" Word [ _*** ] |
                "int:2" Word [ _** _* "嘟"* ] |
                "int:3" Word [ _*** ] |
                "int:4" Word [ _*** ] |
                "int:5" Word [ "嘟"*** ] |
                "int:6" Word [ _*** ] |
                "int:7" Word [ "嘟"*** ] |
                "int:8" Word [ _*** ] |

                // Outro ring-out
                "o:1" Word [ _*** ] |
            ]}
        ]
        Sections: [
            {verse Verse [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ] }
            ]}
            {chorus Chorus [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:1" | ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "c:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c:3" | @ 1 2 ; "c3:3" | @ 3 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:4" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:5" | @ 1 2 ; "c3:5" | @ 3 ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "c:6" | @ 1 2 ; "c3:6" | @ 3 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:7" | @ 1 2 ; "c3:7" | @ 3 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:8" | @ 1 2 ; "c3:8" | @ 3 ] }
            ]}
            {bridge Bridge [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "b:1" | ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "b:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "b:3" | ] }
                { chord [ "Bm7" 1 ] guitar [ "Bm7" 1 ] lyrics [ "b:4" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "b:5" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "b:6" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "b:7" | ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "b:8" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "b:9" | ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "b:10" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "b:11" | ] }
                { chord [ "Bm7" 1 ] guitar [ "Bm7" 1 ] lyrics [ "b:12" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "b:13" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "b:14" | ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "b1:15" | @ 1 ; "b2:15" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "b1:16" | @ 1 ; "b2:16" | @ 2 ] }
            ]}
            {interlude Interlude [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "int:1" | ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "int:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "int:3" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "int:4" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "int:5" | ] }
                { chord [ "D/#F" 1 ] guitar [ "D/#F" 1 ] lyrics [ "int:6" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "int:7" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "int:8" | ] }
            ]}
            {outro Outro [
                { chord [ "G" 1 ] guitar [ "G" 1 "o:strum" | ] lyrics [ "o:1" | ] }
            ]}
        ]
        Form: verse chorus bridge interlude verse chorus bridge chorus outro
    }
}
