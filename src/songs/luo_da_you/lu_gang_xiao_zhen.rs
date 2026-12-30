use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 鹿港小镇 (Lu Gang Xiao Zhen) - 罗大佑 (Luo Dayou)
// Source: Guitar-Books-09.pdf pp.7-11 (pp.50-54, 罗大佑 词曲 / 李刚 编配, 1=C/Am 4/4)
// Lang: CN
// Status: playtest
// Tags: folk, rock, classic
pub fn new_tab() -> Tab {
    tab! {
        "0482b591-900d-4fef-943b-e3f9d0ca3e13"
        Meta: A Minor 4 _4 128
        Tracks: [
            {chord Chord [
                $duration = _1
                "Am" Chord ( 6: 3- 5 )
                "Dm7" Chord ( 2: 3- 5 7- )
                "E" Chord ( 3: 3 5 )
                "G" Chord ( 5: 3 5 )
                "F" Chord ( 4: 3 5 )
                "Bb" Chord ( 7b: 3 5 )
                "Esus4" Chord ( 3: 4 5 )
                $duration = _1_2
                "Dm7,Bm7-5" Chord [ ( 2: 3- 5 7- ) ( 7: 3- 5% 7- ) ] |
                "Esus4,E" Chord [ ( 3: 4 5 ) ( 3: 3 5 ) ] |
                "Dm7,E" Chord [ ( 2: 3- 5 7- ) ( 3: 3 5 ) ] |
                "F,C" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                "Bb,E/#G" Chord [ ( 7b: 3 5 ) ( 3: 3 5 /3 ) ] |
                $duration = _1_8
                "Amsus4,Am,G" Chord [ ( 6: 4 5 **+) ( 6: 3- 5 ) ( 5: 3 5 ) ] |
                "F6,F,Em" Chord [ ( 4: 3 5 6 **+) ( 4: 3 5 ) ( 3: 3- 5 ) ] |
                "F,F6,E" Chord [ ( 4: 3 5 *+) ( 4: 3 5 6 ) ( 3: 3 5 **) ] |
                "Am,G,Am,C" Chord [ ( 6: 3- 5 *) ( 5: 3 5 ) ( 6: 3- 5 *+) ( 1: 3 5 *) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Am" Shape ( _ 0 2 2 1 0 )
                "Dm7" Shape ( _ _ 0 2 1 1 )
                "E" Shape ( 0 2 2 1 0 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "Bb" Shape ( _ 0 2 2 2 0 ) +1
                "Esus4" Shape ( 0 2 2 2 0 0 )
                $duration = _1_2
                "Dm7,Bm7-5"
                    "Dm7;1" Shape ( _ _ 0 2 1 1 )
                    "Bm7-5" Shape ( _ 2 3 2 3 _ ) |
                "Esus4,E"
                    "Esus4;1" Shape ( 0 2 2 2 0 0 )
                    "E;1" Shape ( 0 2 2 1 0 0 ) |
                "Dm7,E"
                    "Dm7;2" Shape ( _ _ 0 2 1 1 )
                    "E;2" Shape ( 0 2 2 1 0 0 ) |
                "F,C"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "C;1" Shape ( _ 3 2 0 1 0 ) |
                "Bb,E/#G"
                    "Bb;1" Shape ( _ 0 2 2 2 0 ) +1
                    "E/#G" Shape ( 4 2 2 1 0 0 ) |
                $duration = _1_8
                "Amsus4,Am,G"
                    "Amsus4" Shape ( _ 0 2 2 3 0 )**+
                    "Am;1" Shape ( _ 0 2 2 1 0 )
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "F6,F,Em"
                    "F6" Shape ( _ _ 3 2 3 1 )**+
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1
                    "Em" Shape ( 0 2 2 0 0 0 ) |
                "F,F6,E"
                    "F;3" Shape ( 0 2 2 1 0 0 ) +1 *+
                    "F6;1" Shape ( _ _ 3 2 3 1 )
                    "E;3" Shape ( 0 2 2 1 0 0 )** |
                "Am,G,Am,C"
                    "Am;2" Shape ( _ 0 2 2 1 0 )*
                    "G;2" Shape ( 3 2 0 0 0 3 )
                    "Am;3" Shape ( _ 0 2 2 1 0 )*+
                    "C;2" Shape ( _ 3 2 0 1 0 )* |

                // Signature Intro syncopated chord hits (p.7)
                "i:1" Pick [ (5 4 3 2 1 **+) (5 4 3 2 1) (6 5 4 3 2 1) ] |
                "i:2" Pick [ (4 3 2 1 **+) (6 5 4 3 2 1) (6 5 4 3 2 1) ] |
                "i:3" Pick [ (4 3 2 1 **) (5 4 3 2 **) ] |
                "i:4" Pick [ (6 5 4 3 2 1 **) (6 5 4 3 2 1 **) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1 (@ 1): 假如你先生来自鹿港小镇...
                "v1:1" Word [ _+ "假", "如" "你", "先", "生" "来" "自" "鹿" ] |
                "v1:2" Word [ "港" "小" "镇"* _** ] |
                "v1:3" Word [ _+ "请", "问" "你", "是", "否"* "看" "见" ] |
                "v1:4" Word [ "我" "的" "爹" "娘" _** ] |
                "v1:5" Word [ _+ "我", "家" "就", "住", "在"* "妈" "祖" ] |
                "v1:6" Word [ "庙" "的" "后" "面"*+ _* ] |
                "v1:7" Word [ _* "卖" "着" "香" "火" "的", "那", "家" ] |
                "v1:8" Word [ "小" "杂" "货" "店"*+ _* ] |
                "v1:9" Word [ _+ "假", "如" "你", "先", "生" "来" "自" "鹿" ] |
                "v1:10" Word [ "港" "小" "镇"* _** ] |
                "v1:11" Word [ _+ "请", "问" "你", "是", "否"* "看" "见" ] |
                "v1:12" Word [ "我" "的" "爱" "人" _** ] |
                "v1:13" Word [ _+ "想", "当" "年", "我", "离" "家" "时"* ] |
                "v1:14" Word [ "她" "一" "十" "八"*+ _* ] |
                "v1:15" Word [ _+ "有", "一" "颗" "善" "良" "的" "心", "和", ] |
                "v1:16" Word [ "一" "卷" "长" "发"** _ ] |
                "v1:17" Word [ _*** ] |

                // Verse 2 (@ 2): 假如你先生回到鹿港小镇...
                "v2:1" Word [ _+ "假", "如" "你", "先", "生" "回" "到" "鹿" ] |
                "v2:2" Word [ "港" "小" "镇"* _** ] |
                "v2:3" Word [ _+ "请", "问" "你", "是", "否"* "告" "诉" ] |
                "v2:4" Word [ "我" "的" "爹" "娘" _** ] |
                "v2:5" Word [ _+ "台", "北" "不", "是", "我" "想" "象" "的" ] |
                "v2:6" Word [ "黄" "金" "天" "堂"*+ _* ] |
                "v2:7" Word [ _ "都" "市" "里" "没" "有" "当" "初" ] |
                "v2:8" Word [ "我" "的" "梦" "想"*+ _* ] |
                "v2:9" Word [ _+ "在", "梦" "里", "我", "再" "度" "回" "到" ] |
                "v2:10" Word [ "鹿" "港" "小" "镇" _** ] |
                "v2:11" Word [ _+ "庙", "里" "膜", "拜", "的" "人" "们"* ] |
                "v2:12" Word [ "依" "然" "虔" "诚" _** ] |
                "v2:13" Word [ _+ "岁", "月" "掩", "不", "住" "爹" "娘"* ] |
                "v2:14" Word [ "纯" "朴" "的" "笑" "容"* _* ] |
                "v2:15" Word [ _+ "梦", "中" "的" "姑" "娘" "依" "然" ] |
                "v2:16" Word [ "长" "发" "迎" "空"** _ ] |

                // Chorus (@ 1 & @ 2): 台北不是我的家...
                "c1:1" Word [ "台" "北" "不" "是" "我" "的" "家" "我", "的", ] |
                "c1:2" Word [ "家" "乡" "没" "有" "霓" "虹" "灯" _ ] |
                "c1:3" Word [ "鹿", "港", "的" "街" "道" "鹿", "港", "的" "渔" "村" ] |
                "c1:4" Word [ "妈", "祖", "庙", "里", "烧" "香" "的" "人"* "们" ] |
                "c:5" Word [ "台" "北" "不" "是" "我" "的" "家" "我", "的", ] |
                "c:6" Word [ "家" "乡" "没" "有" "霓" "虹" "灯" _ ] |
                "c1:7" Word [ "鹿", "港", "的" "清" "晨" "鹿", "港", "的" "黄" "昏" ] |
                "c:8" Word [ "徘" "徊" "在", "文", "明" "里" "的"* "人" ] |
                "c:9" Word [ "们"*** ] |
                "c:10" Word [ _*** ] |

                "c2:1" Word [ "再", "度", "我" "唱" "起" "这" "首" "歌" "我", "的", ] |
                "c2:2" Word [ "歌" "中" "和" "有" "风" "雨" "声" _ ] |
                "c2:3" Word [ "归", "不", "得", "的", "家" "园" "鹿", "港", "的" "小" "镇" ] |
                "c2:4" Word [ "当" "年" "离", "家", "的" "年" "轻" "人"* ] |
                "c2:7" Word [ "繁", "荣", "的" "都" "市" "过", "渡", "的" "小" "镇" ] |

                // Coda (pp.10-11): 听说他们挖走了家乡的红砖...
                "d:1" Word [ "听", "说", "他", "们", "挖", "走", "了", "家", "乡", "的", "红", "砖", _* ] |
                "d:2" Word [ "砌" "上" "了" "水" "泥" "墙" _* ] |
                "d:3" Word [ "家", "乡", "的", "人", "们", "得", "到", "他", "们", "想", "要", "的", "却" "又" ] |
                "d:4" Word [ "失", "去", "他", "们", "拥" "有" "的"* _* ] |
                "d:5" Word [ "门" "上", "的", "一" "块" "斑" "驳", "的", "木" "板" ] |
                "d:6" Word [ "刻", "着", "这", "么", "几" "句" "话"* _* ] |
                "d:7" Word [ "子" "子" "孙" "孙" "永" "宝" "用" _ ] |
                "d:8" Word [ "世", "世", "代", "代", "传" "香" "火"* _* ] |
                "d:9" Word [ "哦"**+ "鹿" "港", "的", ] |
                "d:10" Word [ "小" "镇"*+ _** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "Amsus4,Am,G" | ] guitar [ "Amsus4,Am,G" | "i:1" | ] }
                { chord [ "F6,F,Em" | ] guitar [ "F6,F,Em" | "i:2" | ] }
                { chord [ "Dm7,Bm7-5" | ] guitar [ "Dm7,Bm7-5" | "i:3" | ] }
                { chord [ "Esus4,E" | ] guitar [ "Esus4,E" | "i:4" | ] }
            ]}
            {verse Verse [
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ] }
                { chord [ "Dm7" 1 ] guitar [ "Dm7" 1 ] lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ] }
                { chord [ "E" 1 ] guitar [ "E" 1 ] lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ] }
                { chord [ "Dm7,E" | ] guitar [ "Dm7,E" | ] lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ] }
                { chord [ "Dm7" 1 ] guitar [ "Dm7" 1 ] lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ] }
                { chord [ "F,F6,E" | ] guitar [ "F,F6,E" | ] lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ] }
                { chord [ "Dm7" 1 ] guitar [ "Dm7" 1 ] lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ] }
                { chord [ "E" 1 ] guitar [ "E" 1 ] lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ] }
                { chord [ "Dm7,E" | ] guitar [ "Dm7,E" | ] lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ] }
                { chord [ "Dm7" 1 ] guitar [ "Dm7" 1 ] lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ] }
                { chord [ "F,F6,E" | ] guitar [ "F,F6,E" | ] lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ] }
                { chord [ "E" 1 ] guitar [ "E" 1 ] lyrics [ "v1:17" | ] }
            ]}
            {chorus Chorus [
                { chord [ "Am,G,Am,C" | ] guitar [ "Am,G,Am,C" | ] lyrics [ "c1:1" | @ 1 ; "c2:1" | @ 2 ] }
                { chord [ "E" 1 ] guitar [ "E" 1 ] lyrics [ "c1:2" | @ 1 ; "c2:2" | @ 2 ] }
                { chord [ "F,C" | ] guitar [ "F,C" | ] lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ] }
                { chord [ "Bb,E/#G" | ] guitar [ "Bb,E/#G" | ] lyrics [ "c1:4" | @ 1 ; "c2:4" | @ 2 ] }
                { chord [ "Am,G,Am,C" | ] guitar [ "Am,G,Am,C" | ] lyrics [ "c:5" | ] }
                { chord [ "E" 1 ] guitar [ "E" 1 ] lyrics [ "c:6" | ] }
                { chord [ "F,C" | ] guitar [ "F,C" | ] lyrics [ "c1:7" | @ 1 ; "c2:7" | @ 2 ] }
                { chord [ "Bb" 1 ] guitar [ "Bb" 1 ] lyrics [ "c:8" | ] }
                { chord [ "Esus4" 1 ] guitar [ "Esus4" 1 ] lyrics [ "c:9" | ] }
                { chord [ "E" 1 ] guitar [ "E" 1 ] lyrics [ "c:10" | ] }
            ]}
            {solo Interlude [
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] }
                { chord [ "E" 1 ] guitar [ "E" 1 ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] }
                { chord [ "Esus4" 1 ] guitar [ "Esus4" 1 ] }
                { chord [ "E" 1 ] guitar [ "E" 1 ] }
            ]}
            {outro Coda [
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "d:1" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "d:2" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "d:3" | ] }
                { chord [ "E" 1 ] guitar [ "E" 1 ] lyrics [ "d:4" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "d:5" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "d:6" | ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "d:7" | ] }
                { chord [ "E" 1 ] guitar [ "E" 1 ] lyrics [ "d:8" | ] }
                { chord [ "Am" 1 ] guitar [ "Am" 1 ] lyrics [ "d:9" | ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "d:10" | ] }
            ]}
        ]
        Form: intro verse chorus solo verse chorus outro
    }
}
