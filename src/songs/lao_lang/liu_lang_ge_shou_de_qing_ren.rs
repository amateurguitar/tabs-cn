use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 流浪歌手的情人 (Liu Lang Ge Shou De Qing Ren) - 老狼 (Lao Lang)
// Source: Guitar-Books-05.pdf pp.96-97 (pp.41-42, 高晓松 词曲 / 张半民 编配, 1=G/Em 2/4)
// Lang: CN
// Status: playtest
// Tags: folk, campus, classic
pub fn new_tab() -> Tab {
    tab! {
        "f3ba7be2-2a4e-442a-af26-800ebdcb37e9"
        Meta: E Minor 2 _4 72
        Tracks: [
            {chord Chord [
                $duration = _1_2
                "Em" Chord ( 6: 3- 5 )
                "Am" Chord ( 2: 3- 5 )
                "G" Chord ( 1: 3 5 )
                "D" Chord ( 5: 3 5 )
                "Bm" Chord ( 3: 3- 5 )
                "C" Chord ( 4: 3 5 )
                "B7" Chord ( 3: 3 5 7- )
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1_2
                "Em" Shape ( 0 2 2 0 0 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "D" Shape ( _ _ 0 2 3 2 )
                "Bm" Shape ( _ 0 2 2 1 0 ) +2
                "C" Shape ( _ 3 2 0 1 0 )
                "B7" Shape ( _ 2 1 2 0 2 )

                // Signature Intro lead melody (p.96 top system, 8 bars in 2/4)
                $duration = _1_8
                "i:1" Pick [ 3@7 3@9 3@9* ] |
                "i:2" Pick [ 3@9, 3@7, 4@9 3@9* ] |
                "i:3" Pick [ 2@7 2@8 2@8* ] |
                "i:4" Pick [ 2@7* 2@7 2@7 ] |
                "i:5" Pick [ 3@9 3@7 4@9 4@9 ] |
                "i:6" Pick [ 4@5, 4@7, 4@9 4@5* ] |
                "i:7" Pick [ 5@7 5@7 5@7, 5@2, 4@2 ] |
                "i:8" Pick [ 4@4 4@5 4@4, 4@5, 4@4, 4@2, ] |

                // Bass walk pickup into Chorus (p.97 bar 4)
                "v2:pickup" Pick [ _* 6@0, 6@2, 6@3 ] |

                // Final chord strum
                $duration = _1_2
                "o:strum" Pick [ (6 5 4 3 2 1) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1 (@ 1): 我只能一再让你相信我...
                "v1:1" Word [ _, "我", "只" "能" "一", "再", ] |
                "v1:2" Word [ _* _ "让", "你", ] |
                "v1:3" Word [ "相"* "信" "我" ] |
                "v1:4" Word [ _** ] |
                "v1:5" Word [ _, "那", "曾", "经", "爱" "过" ] |
                "v1:6" Word [ "你", "的", "人" _ "那" ] |
                "v1:7" Word [ "就"* "是" "我" ] |
                "v1:8" Word [ _* _ "在" ] |
                "v1:9" Word [ "远", "远", "的" "离" "开", "你", ] |
                "v1:10" Word [ _* _, "离", "开" ] |
                "v1:11" Word [ "喧" "嚣" "的" "人" ] |
                "v1:12" Word [ "群"** ] |
                "v1:13" Word [ "我"* _ "请", "你", ] |
                "v1:14" Word [ "做", "一", "个" _, "流", "浪" ] |
                "v1:15" Word [ "歌" "手" "的" "情" ] |
                "v1:16" Word [ "人"** ] |
                "v1:17" Word [ _** ] |

                // Verse 2 (@ 2): 我只能一再让你相信我...
                "v2:1" Word [ _, "我", "只" "能" "一", "再", ] |
                "v2:2" Word [ _* _ "让", "你", ] |
                "v2:3" Word [ "相"* "信" "我" ] |
                "v2:4" Word [ _** ] |
                "v2:5" Word [ "总", "是", "有", "人", "牵" "着" ] |
                "v2:6" Word [ "我", "的", "手" "让" "我" ] |
                "v2:7" Word [ "跟"* "你" "走" ] |
                "v2:8" Word [ _* _ "在" ] |
                "v2:9" Word [ "你", "身", "后" "人" "们" ] |
                "v2:10" Word [ "传", "说", "中" _ "的" ] |
                "v2:11" Word [ "苍" "凉" "的" "远" ] |
                "v2:12" Word [ "方"** ] |
                "v2:13" Word [ "我"* "和", "你", "的" ] |
                "v2:14" Word [ "爱"* "情" "在" ] |
                "v2:15" Word [ "四" "季" "传"* ] |
                "v2:16" Word [ "唱"** ] |
                "v2:17" Word [ _* _, "我", "很" ] |

                // Chorus (@ 1 2): 我不能交给爱人的生命...
                "c:1" Word [ "我"+ "不", "能"* ] |
                "c:2" Word [ "交" "给" "爱" "人", "的", ] |
                "c:3" Word [ "生"*+ "命" ] |
                "c:4" Word [ _* _, "我", "很" ] |
                "c:5" Word [ "我"+ "不", "能"* ] |
                "c:6" Word [ "带", "来", "幸", "福", "的"* ] |
                "c:7" Word [ "旋"*+ "律" ] |
                "c:8" Word [ _* "我", "只", "能" ] |
                "c:9" Word [ _* "给" "你" ] |
                "c:10" Word [ "一" "间" "小", "小", "的" ] |
                "c:11" Word [ "阁"*+ "楼" ] |
                "c:12" Word [ _* "一" "扇" ] |
                "c:13" Word [ "朝" "北" "的"* ] |
                "c:14" Word [ "窗"* "让" "你" ] |
                "c:15" Word [ "望"* "见" "星" ] |
                "c:16" Word [ "斗"** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:1" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:3" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:4" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 "i:5" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 "i:6" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:7" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:8" | ] }
            ]}
            {verse Verse [
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ] }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 @ 1 ; "Em" 1 "v2:pickup" | @ 2 ]
                    lyrics [ "v1:17" | @ 1 ; "v2:17" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c:1" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:2" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:3" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:4" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "c:5" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c:6" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:7" | ] }
                { chord [ "Bm" 1 ] guitar [ "Bm" 1 ] lyrics [ "c:8" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c:9" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "c:10" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:11" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:12" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "c:13" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "c:14" | ] }
                { chord [ "B7" 1 ] guitar [ "B7" 1 ] lyrics [ "c:15" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c:16" | ] }
            ]}
            {solo Interlude [
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:1" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:2" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:3" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:4" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 "i:5" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 "i:6" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "i:7" | ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 "v2:pickup" | ] lyrics [ "v2:17" | ] }
            ]}
            {outro Outro [
                { chord [ "Em" 1 ] guitar [ "Em" 1 "o:strum" | ] }
            ]}
        ]
        Form: intro verse verse chorus solo chorus outro
    }
}
