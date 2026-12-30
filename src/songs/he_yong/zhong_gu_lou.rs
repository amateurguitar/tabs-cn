use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 钟鼓楼 (Zhong Gu Lou) - 何勇 (He Yong)
// Source: Guitar-Books-04.pdf pp.72-76 (book pp.89-93, 1=G 2/4, 民谣吉他进阶指南)
// Lang: CN
// Status: playtest
// Tags: rock, folk, classic
pub fn new_tab() -> Tab {
    tab! {
        "92be5a5c-122d-4ab4-984b-46167b84862c"
        Meta: G Major 2 _4 104
        Tracks: [
            {chord Chord [
                $duration = _1_2
                "C9" Chord ( 4: 3 5 9 )
                "G" Chord ( 1: 3 5 )
                "C" Chord ( 4: 3 5 )
                $duration = _1_4
                "C9,G" Chord [ ( 4: 3 5 9 ) ( 1: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1_2
                "C9;hi" Shape ( 3 2 _ 2 3 3 ) +5
                "C9" Shape ( _ 3 2 0 3 3 )
                "G" Shape ( 3 2 0 0 3 3 )
                "C" Shape ( 3 3 2 0 1 0 )
                $duration = _1_4
                "C9,G"
                    "C9;1" Shape ( _ 3 2 0 3 3 )
                    "G;1" Shape ( 3 2 0 0 3 3 ) |

                // Signature Intro / Outro Riff TAB (C9 -> G with 1st-string 3p0 pull-off)
                $duration = _1_8
                "r:c9hi" Pick [ 6 5, 3, 1, 2, 3 ] |
                "r:c9lo" Pick [ 5 4, 3, 1, 2, 3 ] |
                "r:g" Pick [ 6 4, 3, 1, 1@0, 2 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1 (28 bars, pp.72-73)
                "v1:1" Word [ _ "我", "的", "家", "就", _ ] |
                "v1:2" Word [ "在" _* _ ] |
                "v1:3" Word [ _, "二", "环", "路", "的", "里", _ ] |
                "v1:4" Word [ "边" _* _ ] |
                "v1:5" Word [ _* _* ] |
                "v1:6" Word [ _ "这", "里", "的", "人", _ ] |
                "v1:7" Word [ "们" _* _ ] |
                "v1:8" Word [ _ "有", "着", "那", "么", "多", "的", ] |
                "v1:9" Word [ "时", "间", _ _* ] |
                "v1:10" Word [ _* _* ] |
                "v1:11" Word [ _ "他", "们", "正", "在", _ ] |
                "v1:12" Word [ "说" "着" _* ] |
                "v1:13" Word [ _ "谁" "家" "的" ] |
                "v1:14" Word [ "三", "长", "两", "短", _* ] |
                "v1:15" Word [ _ "他", "们", "正", "在", _ ] |
                "v1:16" Word [ "看", "着", "你" _* ] |
                "v1:17" Word [ _ "掏", "出", "什", "么", "牌", "子", ] |
                "v1:18" Word [ "的", "烟", _ _* ] |
                "v1:19" Word [ _* _* ] |
                "v1:20" Word [ _, "小", "饭", "馆", "里", "面", _ ] |
                "v1:21" Word [ "辛", "勤", "的" "是" _ ] |
                "v1:22" Word [ _ "外" "地" "的" ] |
                "v1:23" Word [ "老", "乡", "们" _* ] |
                "v1:24" Word [ _* _* ] |
                "v1:25" Word [ _, "他", "们", "的", "脸", "色", _ ] |
                "v1:26" Word [ _* _* ] |
                "v1:27" Word [ _, "像" "我", "一", "样", _ ] |
                "v1:28" Word [ _* _* ] |

                // Verse 2 (28 bars, pp.73-74)
                "v2:1" Word [ _, "单" "车", "踏", "着", _ ] |
                "v2:2" Word [ "落" "叶" _* ] |
                "v2:3" Word [ _, "看", "着", "夕", "阳", "不", _ ] |
                "v2:4" Word [ "见" _* _ ] |
                "v2:5" Word [ _, "银", "锭", "桥", "再", "也", _ ] |
                "v2:6" Word [ "望", "不", "清" _* ] |
                "v2:7" Word [ _, "望" "不", "清", "那", _ ] |
                "v2:8" Word [ "西", "山", _ _* ] |
                "v2:9" Word [ _* _* ] |
                "v2:10" Word [ _, "水", "中", "的", "荷", "花", _ ] |
                "v2:11" Word [ _* _* ] |
                "v2:12" Word [ _, "它", "的", "叶", "子", "已", _ ] |
                "v2:13" Word [ "残" _* _ ] |
                "v2:14" Word [ _* _* ] |
                "v2:15" Word [ _, "倒", "影", "中", "的", "月", _ ] |
                "v2:16" Word [ "亮" _* _ ] |
                "v2:17" Word [ _, "在", "和", "路", "灯", "谈", _ ] |
                "v2:18" Word [ "判" _* _ ] |
                "v2:19" Word [ _* _* ] |
                "v2:20" Word [ _ "说", "着", "明", "儿", "早", "晨", ] |
                "v2:21" Word [ _* _* ] |
                "v2:22" Word [ _ "是", "谁", "生" "火" ] |
                "v2:23" Word [ "做" "饭" _* ] |
                "v2:24" Word [ _ "说", "着", "明", "儿", "早", "晨", ] |
                "v2:25" Word [ _* _* ] |
                "v2:26" Word [ _ "是", "吃", "油" "条" ] |
                "v2:27" Word [ "饼" "干" _* ] |
                "v2:28" Word [ _* _* ] |

                // Chorus (20 bars, p.75)
                "c:1" Word [ _, "钟", "鼓", "楼", "吸", "着", _ ] |
                "c:2" Word [ "那", "尘", "烟" _* ] |
                "c:3" Word [ _, "任", "你", "们", "画", "着", _ ] |
                "c:4" Word [ "它", "的", "脸" _* ] |
                "c:5" Word [ _, "你", "的", "声", "音", "我", _ ] |
                "c:6" Word [ "听", "不", "见" _* ] |
                "c:7" Word [ _, "现", "在", "太", "吵", "太", _ ] |
                "c:8" Word [ "乱" _ _* ] |
                "c:9" Word [ _, "你", "已", "经", "看", "了", _ ] |
                "c:10" Word [ "这", "么", "长", "的", "时", "间", _ ] |
                "c:11" Word [ _, "你", "怎", "么", "还", "不", _ ] |
                "c:12" Word [ "发" "言" _* ] |
                "c:13" Word [ _, "是", "谁", "出", "的", "题", _ ] |
                "c:14" Word [ "这", "么", "的", "难", _* ] |
                "c:15" Word [ _, "到", "处", "全", "都", "是", _ ] |
                "c:16" Word [ "正", "确", "答", "案", _* ] |
                "c:17" Word [ _, "是", "谁", "出", "的", "题", _ ] |
                "c:18" Word [ "这", "么", "的", "难", _* ] |
                "c:19" Word [ _, "到", "处", "全", "都", "是", _ ] |
                "c:20" Word [ "正", "确", "答" "案"* ] |

                // Outro / Reprise (20 vocal bars + 3 fade bars, pp.75-76)
                "o:1" Word [ _ "我", "的", "家", "就", _ ] |
                "o:2" Word [ "在" _* _ ] |
                "o:3" Word [ _, "二", "环", "路", "的", "里", _ ] |
                "o:4" Word [ "边" _* _ ] |
                "o:5" Word [ _* _* ] |
                "o:6" Word [ _ "我", "的", "家", "就", _ ] |
                "o:7" Word [ "在" _* _ ] |
                "o:8" Word [ _, "钟", "鼓", "楼", "的", "这", _ ] |
                "o:9" Word [ "边" _* _ ] |
                "o:10" Word [ _* _* ] |
                "o:11" Word [ _ "我", "的", "家", "就", _ ] |
                "o:12" Word [ "在" _* _ ] |
                "o:13" Word [ _, "这", "个", "大", "院", "的", _ ] |
                "o:14" Word [ "里" "边" _* ] |
                "o:15" Word [ _* _* ] |
                "o:16" Word [ _, "我", "的", "家", "我", "的", _ ] |
                "o:17" Word [ "家", "我", "的", "家", "就"* ] |
                "o:18" Word [ "在"* _* ] |
                "o:19" Word [ _, "这", "个", "地", "球", "的", _ ] |
                "o:20" Word [ "上", "边", _ _* ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ; "r:c9hi" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "r:g" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ; "r:c9hi" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "r:g" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ; "r:c9hi" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "r:g" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ; "r:c9hi" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "r:g" | ] }
            ]}
            {verse Verse1 [
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ] lyrics [ "v1:1" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:2" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v1:3" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:4" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "v1:5" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ] lyrics [ "v1:6" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:7" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v1:8" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:9" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "v1:10" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ] lyrics [ "v1:11" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:12" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v1:13" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:14" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ] lyrics [ "v1:15" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:16" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v1:17" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:18" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "v1:19" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ] lyrics [ "v1:20" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:21" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v1:22" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:23" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "v1:24" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ] lyrics [ "v1:25" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:26" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v1:27" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:28" | ] }
            ]}
            {interlude Verse2 [
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:1" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:2" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:3" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:4" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:5" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:6" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:7" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:8" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "v2:9" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:10" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:11" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:12" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:13" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "v2:14" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:15" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:16" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:17" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:18" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "v2:19" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:20" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:21" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:22" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:23" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:24" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:25" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "v2:26" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v2:27" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "v2:28" | ] }
            ]}
            {bridge Break [
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] }
            ]}
            {chorus Chorus [
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:1" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:2" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:3" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:4" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:5" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:6" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:7" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:8" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:9" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:10" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:11" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:12" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:13" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:14" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:15" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:16" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:17" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:18" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:19" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:20" | ] }
            ]}
            {outro Outro [
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ] lyrics [ "o:1" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "o:2" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "o:3" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "o:4" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "o:5" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ] lyrics [ "o:6" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "o:7" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "o:8" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "o:9" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "o:10" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ] lyrics [ "o:11" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "o:12" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "o:13" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "o:14" | ] }
                { chord [ "C9,G" | ] guitar [ "C9,G" | ] lyrics [ "o:15" | ] }
                { chord [ "C9" 1 ] guitar [ "C9;hi" 1 ] lyrics [ "o:16" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "o:17" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ] lyrics [ "o:18" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "o:19" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ; "r:c9lo" | ] lyrics [ "o:20" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "r:g" | ] }
                { chord [ "C9" 1 ] guitar [ "C9" 1 ; "r:c9lo" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "r:g" | ] }
            ]}
        ]
        Form: intro verse intro interlude bridge bridge chorus intro outro
    }
}
