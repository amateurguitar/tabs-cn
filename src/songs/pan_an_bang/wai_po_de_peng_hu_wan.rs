use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 外婆的澎湖湾 (Wai Po De Peng Hu Wan) - 潘安邦 (Pan Anbang)
// Source: Guitar-Books-06.pdf pp.52-53 (book pp.158-159, Key: G 2/4)
// Lang: CN
// Status: playtest
// Tags: folk, campus, classic
pub fn new_tab() -> Tab {
    tab! {
        "c5dc8085-4d52-4c54-abdb-1c670b847594"
        Meta: G Major 2 _4 108
        Tracks: [
            {chord Chord [
                $duration = _1_2
                "G" Chord ( 1: 3 5 )
                "C" Chord ( 4: 3 5 )
                "Am" Chord ( 2: 3- 5 )
                "D" Chord ( 5: 3 5 )
                "D7" Chord ( 5: 3 5 7- )
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1_2
                "G" Shape ( 3 2 0 0 0 3 )
                "C" Shape ( _ 3 2 0 1 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                "D7" Shape ( _ _ 0 2 1 2 )
                // Signature Intro melody + bass TAB (pp.52 lines 1-2, 2/4 = 4 eighths per bar)
                $duration = _1_8
                "i:1" Pick [ (6@3 2@3) 3@0 4@0 2@3 ] |
                "i:2" Pick [ (6@3 1@3) 3@0 4@0 2@3 ] |
                "i:3" Pick [ (5@3 1@0) 3@0 4@2 2@1 ] |
                "i:4" Pick [ (5@0 1@5) 3@2 4@2 1@0 ] |
                "i:5" Pick [ (4@0 1@2) 3@2 2@1 2@3 ] |
                "i:6a" Pick [ (4@0 1@5 *) 2@1* ] |
                "i:7a" Pick [ (6@3 1@7) 3@0 2@0 1@3 ] |
                "i:8a" Pick [ (6@3 2@3) 3@0 2@0 3@0 ] |
                "i:6b" Pick [ (4@0 1@5 *) 1@7 1@5 ] |
                "i:7b" Pick [ (6@3 1@3) 3@0 2@0 3@0 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                "empty" Word [ _** ] |

                // Verse 1 (@ 1): 晚风轻拂澎湖湾...
                "v1:1" Word [ "晚" "风" "轻" "拂" ] |
                "v1:2" Word [ "澎" "湖" "湾"* ] |
                "v1:3" Word [ "白" "浪" "逐" "沙" ] |
                "v1:4" Word [ "滩，"** ] |
                "v1:5" Word [ "没" "有" "椰" "林" ] |
                "v1:6" Word [ "缀" "斜" "阳，"* ] |
                "v1:7" Word [ "只", "是", "一", "片", "海" "蓝" ] |
                "v1:8" Word [ "蓝，"** ] |
                "v1:9" Word [ "坐" "在" "门", "前", "的" ] |
                "v1:10" Word [ "矮" "墙" "上"* ] |
                "v1:11" Word [ "一" "遍" "遍" "怀" ] |
                "v1:12" Word [ "想，"** ] |
                "v1:13" Word [ "也", "是", "黄" "昏" "的" ] |
                "v1:14" Word [ "沙" "滩" "上"* ] |
                "v1:15" Word [ "有", "着", "脚", "印", "两" "对" ] |
                "v1:16" Word [ "半。"** ] |

                // Verse 2 (@ 2): 那是外婆柱着杖...
                "v2:1" Word [ "那" "是" "外" "婆" ] |
                "v2:2" Word [ "柱" "着" "杖"* ] |
                "v2:3" Word [ "将" "我" "手" "轻", "轻", ] |
                "v2:4" Word [ "挽，"** ] |
                "v2:5" Word [ "踩" "着" "薄" "暮" ] |
                "v2:6" Word [ "走" "向" "余" "晖" ] |
                "v2:7" Word [ "暖", "暖", "的", "澎", "湖"* ] |
                "v2:8" Word [ "湾，"** ] |
                "v2:9" Word [ "一", "个", "脚" "印" "是" ] |
                "v2:10" Word [ "笑" "语" "一" "串" ] |
                "v2:11" Word [ "消" "磨" "许", "多", "时" ] |
                "v2:12" Word [ "光，"** ] |
                "v2:13" Word [ "直" "到" "夜" "色" ] |
                "v2:14" Word [ "吞", "没", "我" "俩" "在" ] |
                "v2:15" Word [ "回" "家" "的" "路" ] |
                "v2:16" Word [ "上。"** ] |

                // Chorus (20 bars, p.53)
                "c:1" Word [ "澎"* "湖"* ] |
                "c:2" Word [ "湾"* _* ] |
                "c:3" Word [ "澎"* "湖"* ] |
                "c:4" Word [ "湾，"** ] |
                "c:5" Word [ "外" "婆"* "的" ] |
                "c:6" Word [ "澎"* "湖"* ] |
                "c:7" Word [ "湾，"** ] |
                "c:8" Word [ _** ] |
                "c:9" Word [ "有"*+ "我" ] |
                "c:10" Word [ "许"* "多" "的" ] |
                "c:11" Word [ "童" "年" "幻"* ] |
                "c:12" Word [ "想，"** ] |
                "c:13" Word [ "阳" "光、" _* ] |
                "c:14" Word [ "沙" "滩、" _* ] |
                "c:15" Word [ "海"* "浪、"* ] |
                "c:16" Word [ "仙"* "人"* ] |
                "c:17" Word [ "掌"* "还" "有" ] |
                "c:18" Word [ "一"*+ "位" ] |
                "c:19" Word [ "老"* "船"* ] |
                "c:20" Word [ "长。"** ] |
            ]}
        ]
        Sections: [
            {intro IntroA [
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:1" | ] lyrics [ "empty" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:2" | ] lyrics [ "empty" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:3" | ] lyrics [ "empty" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ; "i:4" | ] lyrics [ "empty" | ] }
                { chord [ "D7" 1 ] guitar [ "D7" 1 ; "i:5" | ] lyrics [ "empty" | ] }
                { chord [ "D7" 1 ] guitar [ "D7" 1 ; "i:6a" | ] lyrics [ "empty" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:7a" | ] lyrics [ "empty" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:8a" | ] lyrics [ "empty" | ] }
            ]}
            {interlude IntroB [
                // Also the D.S. (S.) interlude after Chorus
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:1" | ] lyrics [ "empty" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:2" | ] lyrics [ "empty" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:3" | ] lyrics [ "empty" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ; "i:4" | ] lyrics [ "empty" | ] }
                { chord [ "D7" 1 ] guitar [ "D7" 1 ; "i:5" | ] lyrics [ "empty" | ] }
                { chord [ "D7" 1 ] guitar [ "D7" 1 ; "i:6b" | ] lyrics [ "empty" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:7b" | ] lyrics [ "empty" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ; "i:7b" | ] lyrics [ "empty" | ] }
            ]}
            {verse Verse [
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ] }
            ]}
            {chorus Chorus [
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c:1" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c:2" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:3" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:4" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:5" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "c:6" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c:7" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c:8" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:9" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:10" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:11" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c:12" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:13" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:14" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "c:15" | ] }
                { chord [ "D" 1 ] guitar [ "D" 1 ] lyrics [ "c:16" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:17" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:18" | ] }
                { chord [ "D7" 1 ] guitar [ "D7" 1 ] lyrics [ "c:19" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "c:20" | ] }
            ]}
        ]
        Form: intro interlude verse verse chorus
    }
}
