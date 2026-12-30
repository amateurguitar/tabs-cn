use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 难舍难分 - 谭咏麟
// Source: F Major Arrangement (4/4, 62 BPM)
// Lang: CN
// Status: playtest
// Tags: mandopop, ballad, acoustic, classic
pub fn new_tab() -> Tab {
    tab! {
        "7f3a2c1e-9b4d-4e6a-8c2f-1a5d7b9e3c4f"
        Meta: F Major 4 _4 62
        Tracks: [
            {chord Chord [
                $duration = _1
                "F" Chord ( 1: 3 5 )
                "Dm" Chord ( 6: 3- 5 )
                "Bb" Chord ( 4: 3 5 )
                "C" Chord ( 5: 3 5 )
                "Am" Chord ( 3: 3- 5 )
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "Dm" Shape ( _ _ 0 2 3 1 )
                "Bb" Shape ( _ 1 3 3 3 1 )
                "C" Shape ( _ 3 2 0 1 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                $duration = _1_8
                "i:1" Pick [ 5 4 3 2 1 2 3 4 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                "v1:1" Word [ "忘" "不" "了" "你" "眼" "中" "那"* ] |
                "v1:2" Word [ "闪" "烁" "的" "泪" "光"* _* ] |
                "v1:3" Word [ "好" "像" "知" "道"* _* _ ] |
                "v1:4" Word [ "我" "说" "谎"* _* _* ] |
                "v1:5" Word [ "我" "茫" "然" "走"* _* _ ] |
                "v1:6" Word [ "错" "了" "地" "方"* _* _ ] |
                "v1:7" Word [ "却" "已" "不" "敢"* _* _ ] |
                "v1:8" Word [ "回" "头" "望"* _* _* ] |
                "v1:9" Word [ "舍" "不" "得" "杏" "花"* _* ] |
                "v1:10" Word [ "春" "雨" "中" "的" "你"* _* ] |
                "v1:11" Word [ "盈" "盈" "的"* _* _* ] |
                "v1:12" Word [ "笑" "语"* _* _* _ ] |
                "v1:13" Word [ "雨" "打" "风" "飘"* _* _ ] |
                "v1:14" Word [ "年" "华" "流" "走"* _* _ ] |
                "v1:15" Word [ "惘" "然" "睡"* _* _* ] |
                "v1:16" Word [ "梦" "中"* _* _* _ ] |
                "v2:1" Word [ "走" "过" "了" "一" "生" "有" "多"* ] |
                "v2:2" Word [ "少" "珍" "重" "时" "光"* _* ] |
                "v2:3" Word [ "与" "你" "爱" "的"* _* _ ] |
                "v2:4" Word [ "人" "分" "享"* _* _* ] |
                "v2:5" Word [ "我" "总" "是" "选"* _* _ ] |
                "v2:6" Word [ "错" "了" "方" "向"* _* _ ] |
                "v2:7" Word [ "伤" "心" "却" "又"* _* _ ] |
                "v2:8" Word [ "不" "能" "忘"* _* _* ] |
                "v2:9" Word [ "放" "不" "开" "魂" "牵"* _* ] |
                "v2:10" Word [ "梦" "系" "爱" "的" "你"* _* ] |
                "v2:11" Word [ "无" "处" "说"* _* _* ] |
                "v2:12" Word [ "凄" "凉"* _* _* _ ] |
                "v2:13" Word [ "回" "首" "灯" "火"* _* _ ] |
                "v2:14" Word [ "已" "阑" "珊" "处"* _* _ ] |
                "v2:15" Word [ "是" "否" "还"* _* _* ] |
                "v2:16" Word [ "有" "你"* _* _* _ ] |
                "c1:1" Word [ "说" "起" "来" "人" "生"* _* ] |
                "c1:2" Word [ "的" "仆" "仆" "风" "尘"* _* ] |
                "c1:3" Word [ "不" "能" "够" "留"* _* _ ] |
                "c1:4" Word [ "一" "点" "回" "忆"* _* _ ] |
                "c1:5" Word [ "难" "舍" "又" "难" "分"* _* ] |
                "c1:6" Word [ "已" "无" "可" "追" "寻"* _* ] |
                "c1:7" Word [ "烟" "消" "云" "散"* _* _ ] |
                "c1:8" Word [ "的" "往" "昔"* _* _* ] |
                "c1:9" Word [ "说" "起" "来" "爱" "情"* _* ] |
                "c1:10" Word [ "的" "悲" "欢" "离" "合"* _* ] |
                "c1:11" Word [ "有" "个" "你" "我"* _* _ ] |
                "c1:12" Word [ "永" "远" "不" "提"* _* _ ] |
                "c1:13" Word [ "相" "偎" "又" "相" "依"* _* ] |
                "c1:14" Word [ "要" "留" "在" "心" "底"* _* ] |
                "c1:15" Word [ "陪" "我" "一" "路"* _* _ ] |
                "c1:16" Word [ "到" "天" "涯"* _* _* ] |
                "c2:1" Word [ "说" "起" "来" "人" "生"* _* ] |
                "c2:2" Word [ "的" "仆" "仆" "风" "尘"* _* ] |
                "c2:3" Word [ "不" "能" "够" "留"* _* _ ] |
                "c2:4" Word [ "一" "点" "回" "忆"* _* _ ] |
                "c2:5" Word [ "难" "舍" "又" "难" "分"* _* ] |
                "c2:6" Word [ "已" "无" "可" "追" "寻"* _* ] |
                "c2:7" Word [ "烟" "消" "云" "散"* _* _ ] |
                "c2:8" Word [ "的" "往" "昔"* _* _* ] |
                "c2:9" Word [ "说" "起" "来" "爱" "情"* _* ] |
                "c2:10" Word [ "的" "悲" "欢" "离" "合"* _* ] |
                "c2:11" Word [ "有" "个" "你" "我"* _* _ ] |
                "c2:12" Word [ "永" "远" "不" "提"* _* _ ] |
                "c2:13" Word [ "相" "偎" "又" "相" "依"* _* ] |
                "c2:14" Word [ "要" "留" "在" "心" "底"* _* ] |
                "c2:15" Word [ "陪" "我" "一" "路"* _* _ ] |
                "c2:16" Word [ "到" "天" "涯"* _* _* ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "F" 1 ] guitar [ "F" 1 ; "i:1" | ] }
                { chord [ "Dm" 1 ] guitar [ "Dm" 1 ; "i:1" | ] }
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ; "i:1" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:1" | ] }
            ]}
            {verse Verse [
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ] }
                { chord [ "Dm" 1 ] guitar [ "Dm" 1 ] lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ] }
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ] lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ] }
                { chord [ "Dm" 1 ] guitar [ "Dm" 1 ] lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ] }
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ] lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ] }
                { chord [ "Dm" 1 ] guitar [ "Dm" 1 ] lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ] }
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ] lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ] }
                { chord [ "Dm" 1 ] guitar [ "Dm" 1 ] lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ] }
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ] lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ] }
            ]}
            {chorus Chorus [
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ] lyrics [ "c1:1" | @ 1 ; "c2:1" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:2" | @ 1 ; "c2:2" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ] }
                { chord [ "Dm" 1 ] guitar [ "Dm" 1 ] lyrics [ "c1:4" | @ 1 ; "c2:4" | @ 2 ] }
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ] lyrics [ "c1:5" | @ 1 ; "c2:5" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:6" | @ 1 ; "c2:6" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "c1:7" | @ 1 ; "c2:7" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ] }
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ] lyrics [ "c1:9" | @ 1 ; "c2:9" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:10" | @ 1 ; "c2:10" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "c1:11" | @ 1 ; "c2:11" | @ 2 ] }
                { chord [ "Dm" 1 ] guitar [ "Dm" 1 ] lyrics [ "c1:12" | @ 1 ; "c2:12" | @ 2 ] }
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ] lyrics [ "c1:13" | @ 1 ; "c2:13" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:14" | @ 1 ; "c2:14" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "c1:15" | @ 1 ; "c2:15" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "c1:16" | @ 1 ; "c2:16" | @ 2 ] }
            ]}
            {outro Outro [
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ; "i:1" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:1" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ; "i:1" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ; "i:1" | ] }
            ]}
        ]
        Form: intro verse chorus verse chorus outro
    }
}
