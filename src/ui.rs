slint::slint! {
#[edition = "1.19"]
import {ListView,ScrollView} from "std-widgets.slint";
component Chip inherits Rectangle {
    in property<string> label;
    in property<bool> active;
    in property<bool> danger;
    in property<length> size: 13px;
    callback hit();
    width: 80px; height: 32px; border-radius: 8px;
    background: touch.has-hover ? (danger ? #522935 : #344255) : active ? #1b4045 : transparent;
    Text { text:parent.label; color:parent.active ? #75dbd4 : parent.danger && touch.has-hover ? #ffacb8 : #c3ccdb; horizontal-alignment:center;font-size:root.size; }
    touch:=TouchArea { mouse-cursor:pointer;clicked=>{root.hit();} }
}
export struct Token {row:int,col:int,value:string,tone:int}
export struct Entry { badge:string, preview:string, pinned:bool, idx:int, count:int, kind:string, thumb:image, pic:bool, pos:int }
export component Panel inherits Window {
    title:"ClipVault · History";background:#101720;
    in-out property<length> panel-height:564px;
    width:520px;height:panel-height;
    in property<[Entry]> items;
    in-out property<int> ai-page;
    in-out property<int> ai-id;
    in-out property<int> ai-task;
    in-out property<int> ai-total;
    in-out property<bool> ai-enabled;
    in-out property<bool> ai-has-key;
    in-out property<bool> ai-busy;
    in-out property<string> ai-text;
    in-out property<string> ai-custom;
    in-out property<string> ai-model;
    in-out property<string> ai-name;
    in-out property<string> ai-base;
    in-out property<string> ai-key;
    in-out property<string> ai-keys;
    in-out property<string> ai-answer;
    in-out property<string> ai-status;
    function open-ai(){root.action("ai-open",root.items.length>0?root.items[root.selected].idx:-1);}
    public function clear-ai(){root.action("ai-close",0);query.focus();}

    in-out property<bool> detail;
    in-out property<bool> rules;
    in-out property<bool> busy;
    in-out property<bool> auto-clean;
    in-out property<bool> auto-json;
    in-out property<bool> auto-group;
    in-out property<int> lang-index;
    in-out property<string> group-name;
    in-out property<string> alias;
    in property<string> original;
    in property<string> extracted;
    in property<bool> is-photo;
    in property<bool> is-file;
    in property<[Token]> tokens;
    in property<int> lines;
    in property<[string]> groups;
    public function back(){root.action("dismiss",0);root.detail=false;root.rules=false;root.settings=false;query.focus();}
    public function find-group(name:string){root.back();root.starred=false;root.category=0;query.text="#"+name;root.filter();}
    in-out property<bool> paused;
    in-out property<bool> automatic;
    in-out property<bool> confirm;
    in-out property<bool> vi:true;
    in-out property<bool> can-paste;
    in-out property<int> selected;
    in-out property<bool> starred;
    in-out property<int> category;
    in-out property<bool> settings;
    in-out property<bool> tools;
    in-out property<bool> images:true;
    in-out property<bool> files:true;
    in-out property<bool> reverse;
    in-out property<bool> collecting;
    in-out property<int> separator;
    in property<int> queued;
    in property<string> notice;
    function apply(op:string){if root.items.length>0 {root.action(op,root.items[root.selected].idx);}}
    callback action(string,int);
    callback search(string);
    public function reset(){root.detail=false;root.rules=false;root.settings=false;root.tools=false;root.category=0;query.text="";query.focus();root.selected=0;root.confirm=false;root.starred=false;list.content-y=0px;}
    function filter(){root.selected=0;root.confirm=false;list.content-y=0px;root.search(query.text);query.focus();}
    if root.ai-page>0: VerticalLayout{
     padding:16px;spacing:7px;
     HorizontalLayout{height:34px;spacing:5px;
      Chip{width:64px;label:root.vi?"‹  Về":"‹  Back";hit=>{root.clear-ai();}}
      Text{text:"ClipVault AI";font-size:21px;font-weight:800;color:#ecf5ff;}
      Chip{width:125px;active:true;label:root.ai-page==1?(root.vi?"Thiết lập":"Settings"):(root.ai-enabled?(root.vi?"AI đang bật":"AI on"):(root.vi?"AI đang tắt":"AI off"));hit=>{if root.ai-page==1{root.action("ai-settings",0);}else{root.ai-enabled=!root.ai-enabled;}}}
     }
     if root.ai-page==2:VerticalLayout{spacing:6px;
      HorizontalLayout{height:32px;spacing:4px;
       for name[i] in ["OpenAI","Gemini","OpenRouter"]:Chip{width:159px;label:name;active:root.ai-id==i;hit=>{root.action("ai-provider",i);}}
      }
      HorizontalLayout{height:32px;spacing:4px;
       for name[i] in ["Ollama","LM Studio","Custom"]:Chip{width:159px;label:name;active:root.ai-id==i+3;hit=>{root.action("ai-provider",i+3);}}
      }
      Text{height:18px;color:#a8bad0;font-size:12px;text:root.ai-id==5?"API base URL · HTTPS / localhost":"API base URL";}
      Rectangle{height:34px;border-radius:7px;background:#1c2735;TextInput{x:10px;width:parent.width - 20px;color:#eef4ff;text<=>root.ai-base;read-only:root.ai-id!=5;single-line:true;vertical-alignment:center;font-size:13px;}}
      Text{height:18px;color:#a8bad0;font-size:12px;text:"Model ID";}
      Rectangle{height:34px;border-radius:7px;background:#1c2735;TextInput{x:10px;width:parent.width - 20px;color:#eef4ff;text<=>root.ai-model;single-line:true;vertical-alignment:center;font-size:14px;}}
      Text{height:18px;color:#a8bad0;font-size:12px;text:root.ai-has-key?(root.vi?"API key · đã lưu, để trống để giữ":"API key · saved, leave blank to keep"):"API key · Windows DPAPI";}
      HorizontalLayout{height:34px;spacing:4px;
       Rectangle{border-radius:7px;background:#1c2735;TextInput{x:10px;width:parent.width - 20px;color:#eef4ff;text<=>root.ai-key;input-type:password;single-line:true;vertical-alignment:center;font-size:14px;}}
       if root.ai-has-key:Chip{label:root.vi?"Xóa khóa":"Forget";danger:true;hit=>{root.action("ai-forget",0);}}
      }
      Text{height:20px;color:#a8bad0;font-size:12px;text:root.vi?"Ctrl + Alt + …   Viết / Dịch / Ngữ pháp / Tóm tắt / AI":"Ctrl + Alt + …   Rewrite / Translate / Grammar / Summary / AI";}
      HorizontalLayout{height:34px;spacing:6px;
       Rectangle{width:102px;background:#1c2735;border-radius:7px;TextInput{x:10px;width:80px;text<=>root.ai-keys;single-line:true;color:#eef4ff;vertical-alignment:center;font-size:14px;}}
       Text{color:#9bb3cc;font-size:12px;text:root.vi?"_ = Space     - = tắt phím":"_ = Space     - = disabled";}
      }
      Text{color:#a8bad0;wrap:word-wrap;font-size:12px;text:root.vi?"Bật AI rồi lưu. Chỉ gửi khi bạn bấm Gửi hoặc Thử kết nối.\nTạm ngưng ghi clipboard khi mở trang này.":"Enable AI and save. Only Send or Test contacts the provider.\nHistory capture pauses while setup is open.";}
     }
     if root.ai-page==1:VerticalLayout{spacing:6px;
      Text{height:21px;overflow:elide;color:#8ae0cc;font-size:13px;text:(root.ai-enabled?"":"OFF · ")+root.ai-name+"  /  "+root.ai-model+"  ·  "+root.ai-base;}
      HorizontalLayout{height:32px;spacing:4px;
       for op[i] in ["Rewrite EN",root.vi?"Dịch Việt":"To Vietnamese","Grammar",root.vi?"Tóm tắt":"Summary"]:Chip{width:118px;label:op;active:root.ai-task==i;hit=>{if !root.ai-busy{root.ai-task=i;}}}
      }
      HorizontalLayout{height:32px;spacing:4px;
       Chip{width:48px;label:"‹";hit=>{if !root.ai-busy{root.ai-task=root.ai-task<=4?11:root.ai-task - 1;}}}
       Chip{width:230px;active:root.ai-task>=4&&root.ai-task<12;label:["Translate EN","Improve writing","Professional","Casual","Shorten","Expand","Write email","Explain code"][root.ai-task>=4&&root.ai-task<12?root.ai-task - 4:0];hit=>{if !root.ai-busy&& !self.active{root.ai-task=4;}}}
       Chip{width:48px;label:"›";hit=>{if !root.ai-busy{root.ai-task=root.ai-task<4||root.ai-task>=11?4:root.ai-task+1;}}}
       Chip{width:145px;label:"Custom prompt";active:root.ai-task==12;hit=>{if !root.ai-busy{root.ai-task=12;}}}
      }
      if root.ai-task==12:Rectangle{height:36px;background:#26364a;border-radius:8px;if root.ai-custom=="":Text{x:10px;text:root.vi?"Nhập yêu cầu riêng…":"Custom instruction…";color:#99abc0;font-size:13px;}TextInput{x:10px;width:parent.width - 20px;text<=>root.ai-custom;read-only:root.ai-busy;single-line:true;vertical-alignment:center;color:#ffffff;font-size:14px;}}
      Text{height:19px;text:(root.vi?"NỘI DUNG SẼ GỬI":"TEXT TO SEND")+(root.ai-text==""?(root.vi?"  ·  Nhập văn bản bên dưới":"  ·  Type below"):"");color:#a4b9d2;font-size:12px;}
      Rectangle{vertical-stretch:1;min-height:50px;background:#192431;border-radius:9px;clip:true;
       ScrollView{x:9px;y:6px;width:parent.width - 18px;height:parent.height - 12px;content-height:max(self.height,source.preferred-height);
        source:=TextInput{width:445px;height:max(parent.height,self.preferred-height);text<=>root.ai-text;read-only:root.ai-busy;wrap:word-wrap;vertical-alignment:top;color:#edf2ff;font-size:14px;}
       }
      }
      Text{height:19px;text:root.vi?"KẾT QUẢ":"RESULT";color:#80e0c9;font-size:12px;}
      Rectangle{vertical-stretch:1;min-height:50px;background:#13292f;border-radius:9px;clip:true;
       ScrollView{x:9px;y:6px;width:parent.width - 18px;height:parent.height - 12px;content-height:max(self.height,answer.preferred-height);
        answer:=TextInput{width:445px;height:max(parent.height,self.preferred-height);text:root.ai-answer;read-only:true;wrap:word-wrap;vertical-alignment:top;color:#e2fcf5;font-size:14px;}
       }
      }
     }
     Text{height:30px;color:#ffc88c;text:root.ai-status;wrap:word-wrap;overflow:elide;font-size:12px;}
     if root.ai-page==2:Chip{height:34px;width:488px;active:true;label:root.vi?"Lưu cấu hình":"Save settings";hit=>{root.action("ai-save",0);}}
     if root.ai-page==1:HorizontalLayout{height:34px;spacing:4px;
      Chip{width:122px;label:root.vi?"Thử kết nối":"Test";hit=>{root.action("ai-test",0);}}
      Chip{width:96px;label:root.vi?"Sao chép":"Copy";hit=>{root.action("ai-copy",0);}}
      if root.can-paste:Chip{width:87px;label:root.vi?"Dán":"Paste";hit=>{root.action("ai-paste",0);}}
      Chip{width:154px;active:true;label:root.ai-busy?(root.vi?"Dừng":"Stop"):(root.vi?"Gửi · ":"Send · ")+root.ai-name;hit=>{root.action(root.ai-busy?"ai-cancel":"ai-send",0);}}
     }
    }
    VerticalLayout {
        visible:root.ai-page==0;
        padding:18px;spacing:10px;
        HorizontalLayout {spacing:6px;height:36px;
            Rectangle {width:36px;border-radius:11px;background:#63e3c7;
                Rectangle{x:13px;y:8px;width:14px;height:17px;border-radius:3px;border-width:2px;border-color:#123534;}
                Rectangle{x:9px;y:12px;width:14px;height:17px;border-radius:3px;border-width:2px;border-color:#123534;background:#63e3c7;}
            }
            Text {text:" ClipVault";color:#f4f8ff;font-weight:800;font-size:22px;}
            if !root.detail && !root.settings && !root.rules:Chip{width:46px;label:"AI";active:true;hit=>{root.open-ai();}}
            if !root.detail && !root.settings && !root.rules:Chip{width:70px;label:root.vi?"Quy tắc":"Rules";hit=>{root.rules=true;}}
            Chip{width:82px;label:root.settings||root.detail||root.rules?(root.vi?"‹  Trở lại":"‹  Back"):(root.vi?"Cài đặt":"Settings");active:root.settings||root.detail||root.rules;hit=>{if root.settings||root.detail||root.rules{root.back();}else{root.settings=true;}}}
            Chip{width:105px;active:!root.paused;label:root.paused?(root.vi?"▶  Tiếp tục":"▶  Resume"):(root.vi?"Ⅱ   Tạm dừng":"Ⅱ   Pause");hit=>{root.paused=!root.paused;}}
        }
        if root.rules:VerticalLayout{spacing:10px;
            Text{height:32px;color:#e5f4ff;font-size:17px;font-weight:700;text:root.vi?"Tự động khi lưu lịch sử":"When capturing new clips";}
            for op[i] in ["auto_clean","auto_json","auto_group"]:Rectangle{height:46px;border-radius:8px;background:#192431;
              Text{x:12px;color:#e1ecfa;font-size:14px;text:i==0?(root.vi?"URL  ·  Bỏ tham số theo dõi":"URL  ·  Remove trackers"):i==1?(root.vi?"JSON  ·  Định dạng dễ đọc":"JSON  ·  Pretty print"):(root.vi?"Xếp vào bộ sưu tập theo loại":"Group by content type");}
              Chip{x:parent.width - 90px;y:7px;active:i==0?root.auto-clean:i==1?root.auto-json:root.auto-group;label:self.active?(root.vi?"Bật":"On"):(root.vi?"Tắt":"Off");hit=>{root.action(op,0);}}
            }
            Text{height:32px;color:#e5f4ff;font-size:17px;font-weight:700;text:root.vi?"Bộ sưu tập":"Collections";}
            Text{height:24px;color:#91aac1;font-size:13px;text:root.vi?"Mở Chi tiết để tạo nhóm hoặc gán từ viết tắt.":"Open Details to assign a group or shortcut.";}
            ListView{for name in root.groups: Chip{height:38px;width:440px;label:"#"+name;hit=>{root.find-group(name);}}}
        }
        if root.detail:VerticalLayout{height:root.height - 94px;spacing:8px;
          HorizontalLayout{height:34px;spacing:6px;
            Text{color:#c3d2e8;text:root.vi?"Bộ sưu tập":"Collection";font-size:13px;}
            Rectangle{width:240px;background:#1c2735;border-radius:7px;
             TextInput{x:10px;width:220px;text<=>root.group-name;single-line:true;color:#eef7ff;font-size:14px;vertical-alignment:center;}}
            Chip{label:root.vi?"Lưu":"Save";active:true;hit=>{root.action("save-tags",0);}}
          }
          if !root.is-photo && !root.is-file: HorizontalLayout{height:34px;spacing:6px;
           Text{color:#c3d2e8;text:root.vi?"Gõ tắt  ;":"Shortcut  ;";font-size:13px;}
           Rectangle{width:240px;background:#1c2735;border-radius:7px;
            TextInput{x:10px;width:220px;text<=>root.alias;single-line:true;color:#eef7ff;font-size:14px;vertical-alignment:center;}}
           Chip{label:root.vi?"Lưu":"Save";active:true;hit=>{root.action("save-tags",0);}}
          }
          if root.is-photo:HorizontalLayout{height:32px;spacing:6px;
           Chip{width:110px;label:root.lang-index==0?"Auto":root.lang-index==1?"Tiếng Việt":"English";active:true;hit=>{root.action("ocr-lang",0);}}
           Chip{width:164px;label:root.busy?"…":(root.vi?"Nhận dạng chữ":"Run OCR");active:true;hit=>{root.action("ocr",0);}}
           Chip{width:160px;label:root.vi?"Sao chép chữ":"Copy OCR";hit=>{root.action("ocr-copy",0);}}
          }
          Text{height:23px;text:root.is-photo?root.original:(root.vi?"XEM TRƯỚC   ·   140 ký tự mỗi dòng":"PREVIEW   ·   140 characters per line");overflow:elide;font-size:13px;color:#84d9c9;}
          Rectangle{vertical-stretch:1;background:#0b111b;border-radius:9px;clip:true;
            if !root.is-photo:ScrollView{content-width:1280px;content-height:max(40px,root.lines*20px + 20px);
             for t in root.tokens:Text{x:10px + t.col*8.25px;y:8px + t.row*20px;height:20px;text:t.value;font-family:"Consolas";font-size:15px;color:t.tone==1?#89a29a:t.tone==2?#a1e9b2:t.tone==3?#ffc789:t.tone==4?#c69fff:#e2eaf5;}
            }
            if root.is-photo:ScrollView{content-height:ocr-text.preferred-height + 22px;ocr-text:=Text{width:430px;x:10px;y:8px;height:self.preferred-height;color:#d8e9fa;wrap:word-wrap;font-size:15px;text:root.extracted==""?(root.vi?"Chọn Nhận dạng chữ để đọc ảnh.":"Choose Run OCR to read this image."):root.extracted;}}
          }
          Text{height:22px;color:#ffcd91;font-size:12px;overflow:elide;text:root.notice!=""?root.notice:root.vi?"Tìm bằng #nhóm hoặc ;từkhóa · Xem trước 250 dòng":"Search #group or ;shortcut · Preview up to 250 lines";}
          HorizontalLayout{height:34px;spacing:6px;
           Chip{width:214px;label:root.vi?"Chép dưới dạng tệp":"Copy as file";active:true;hit=>{root.action("export",0);}}
           Chip{width:188px;label:root.vi?"Mở thư mục xuất":"Open output folder";hit=>{root.action("folder",0);}}
          }
        }
        if root.settings: VerticalLayout {spacing:9px;
         for key[i] in ["lang","startup","images","files","reverse","separator"]:Rectangle{height:42px;border-radius:8px;background:#192431;
          Text{x:12px;color:#e6eef9;font-size:14px;text:i==0?(root.vi?"Ngôn ngữ":"Language"):i==1?(root.vi?"Khởi động cùng Windows":"Start at login"):i==2?(root.vi?"Lưu ảnh · tối đa 16 MiB":"Capture images · max 16 MiB"):i==3?(root.vi?"Lưu danh sách tệp":"Capture file lists"):i==4?(root.vi?"Thứ tự dán":"Paste order"):(root.vi?"Phân cách khi gộp":"Merge separator");}
          Chip{x:parent.width - 138px;y:5px;width:132px;active:true;label:i==0?(root.vi?"Tiếng Việt":"English"):i==4?(root.reverse?"LIFO":"FIFO"):i==5?(root.separator==0?(root.vi?"Xuống dòng":"New line"):root.separator==1?",":root.separator==2?(root.vi?"Khoảng trắng":"Space"):"JSON"):((i==1?root.automatic:i==2?root.images:root.files)?(root.vi?"Bật":"On"):(root.vi?"Tắt":"Off"));hit=>{root.action(key,0);}}
         }
         Text{color:#a6b7cd;font-size:13px;text:root.vi?"Alt + V   Lịch sử      ·      Alt + Shift + V   Dán chữ\nCtrl + Alt + V   Dán tiếp      ·      Alt + Shift + C   Gom / gộp":"Alt + V   History      ·      Alt + Shift + V   Plain text\nCtrl + Alt + V   Next      ·      Alt + Shift + C   Collect / merge";}
        }
        VerticalLayout{visible:!root.settings&&!root.detail&&!root.rules;max-height:self.visible?root.height:0px;min-height:0px;spacing:8px;
        Rectangle {height:44px;border-radius:10px;background:#1c2735;border-width:1px;border-color:query.has-focus?#51cdb7:#324357;
            FocusScope {
                Text {x:14px;color:#9aaec1;font-size:15px;text:query.text==""?(root.vi?"Tìm không dấu, #nhóm, ;gõtắt…":"Search history, #group, ;shortcut…"):"";}
                query:=TextInput{x:14px;width:parent.width - 56px;height:100%;vertical-alignment:center;single-line:true;color:#f6f9ff;font-size:15px;
                key-pressed(e)=>{
                    if root.ai-page!=0{if e.text==Key.Escape{root.clear-ai();}return accept;}
                    if e.text==" "&&e.modifiers.control{root.open-ai();return accept;}
                    if e.text==Key.Return && e.modifiers.shift {root.apply("plain");return accept;}
                    if e.text==Key.Delete && query.text=="" {root.apply("delete");return accept;}
                    if e.text=="p" && e.modifiers.control {root.apply("pin");return accept;}
                    if e.text==Key.F2{root.apply("detail");return accept;}
                    if e.text==Key.Tab{root.tools=!root.tools;return accept;}
                    if e.text==Key.Escape{root.action("hide",0);return accept;}
                    if e.text==Key.DownArrow || e.text==Key.UpArrow{
                        root.selected=max(0,min(root.items.length - 1,root.selected + (e.text==Key.DownArrow?1:-1)));
                        if root.selected * 66px + list.content-y < 0px {list.content-y=-root.selected * 66px;}
                        if (root.selected + 1) * 66px + list.content-y > list.height {list.content-y=list.height - (root.selected + 1) * 66px;}
                        return accept;
                    }
                    return reject;
                }
                    edited=>{root.filter();}
                    accepted=>{if root.items.length>0{root.action("paste",root.items[root.selected].idx);}}
                }
                if query.text!="":Chip{x:parent.width - 38px;y:6px;width:32px;label:"×";size:18px;hit=>{query.text="";root.filter();}}

            }
        }
        HorizontalLayout{height:32px;spacing:4px;
            for title[i] in [root.vi?"Tất cả":"All",root.vi?"Chữ":"Text",root.vi?"Ảnh":"Images",root.vi?"Tệp":"Files"]:Chip{width:64px;label:title;active:!root.starred&&root.category==i;hit=>{root.category=i;root.starred=false;root.filter();}}
            Chip{width:108px;label:root.vi?"★  Đã ghim":"★  Pinned";active:root.starred;hit=>{root.starred=true;root.category=0;root.filter();}}
            Text{horizontal-alignment:right;color:#9fadc0;font-size:13px;text:root.paused?(root.vi?"Đã tạm dừng":"Paused"):root.items.length+(root.vi?" mục":" items");}
        }
        if root.tools:VerticalLayout{height:68px;spacing:4px;
         HorizontalLayout{spacing:2px;for op[i] in ["upper","lower","trim","unique","sort"]:Chip{width:94px;active:true;label:i==0?"ABC":i==1?"abc":i==2?"Trim":i==3?(root.vi?"Lọc trùng":"Unique"):(root.vi?"Sắp xếp":"Sort");hit=>{root.apply(op);}}}
         HorizontalLayout{spacing:2px;for op[i] in ["plain","pretty","compact","clean"]:Chip{width:118px;active:true;label:i==0?(root.vi?"Chỉ chữ":"Plain text"):i==1?"JSON format":i==2?"JSON minify":"Clean URL";hit=>{root.apply(op);}}}
        }
        Rectangle{
            if root.items.length==0: VerticalLayout{alignment:center;spacing:10px;
                Text{horizontal-alignment:center;color:#e4edf8;font-weight:700;font-size:18px;text:query.text!=""?(root.vi?"Không có kết quả":"No matches"):root.starred?(root.vi?"Chưa có mục ghim":"No pins yet"):(root.vi?"Lịch sử trống":"No clips yet");}
                Text{horizontal-alignment:center;color:#a1b2c8;font-size:14px;text:query.text!=""?(root.vi?"Thử một từ khóa khác":"Try another keyword"):root.starred?(root.vi?"Chọn ☆ để ghim một mục":"Select ☆ to pin a clip"):(root.vi?"Sao chép văn bản rồi nhấn Alt + V":"Copy some text, then press Alt + V");}
            }
            list:=ListView{
                for item[i] in root.items: Rectangle{
                    height:66px;
                    Rectangle{height:60px;border-radius:10px;background:area.has-hover?#263849:i==root.selected?#1a353c:#192431;
                        border-width:1px;border-color:i==root.selected?#428a84:transparent;
                        if item.pic: Image{x:7px;y:6px;width:48px;height:48px;source:item.thumb;}
                        Text{x:item.pic?63px:14px;y:9px;height:21px;width:parent.width - self.x - 140px;text:item.preview;overflow:elide;color:#edf3fc;font-size:15px;}
                        Text{x:item.pic?63px:14px;y:32px;height:18px;width:parent.width - self.x - 140px;overflow:elide;color:#9db1c8;font-size:12px;text:item.badge+(item.pic?(root.vi?"Hình ảnh":"Image"):item.kind=="Files"?(root.vi?"Tệp / thư mục":"Files / folders"):(item.kind=="Text"&&root.vi?"Văn bản":item.kind)+"  ·  "+item.count+(root.vi?" ký tự":" characters"));}
                        Chip{x:parent.width - 132px;y:14px;width:38px;active:item.pos>0;label:item.pos>0?item.pos+"":"+";size:17px;hit=>{root.action("queue",item.idx);}}
                        area:=TouchArea{x:0px;y:0px;height:60px;width:parent.width - 136px;mouse-cursor:pointer;
                         pointer-event(e)=>{if e.button==PointerEventButton.right && e.kind==PointerEventKind.down{root.selected=i;root.tools=true;}}
                         clicked=>{if root.tools{root.selected=i;}else{root.action("paste",item.idx);}}}
                        Chip{x:parent.width - 90px;y:14px;width:38px;label:item.pinned?"★":"☆";size:19px;active:item.pinned;hit=>{root.action("pin",item.idx);}}
                        Chip{x:parent.width - 48px;y:14px;width:36px;label:"×";size:19px;danger:true;hit=>{root.action("delete",item.idx);}}
                    }
                }
            }
        }
        if root.notice!="":Text{height:18px;color:#ffcd91;text:root.notice;font-size:12px;overflow:elide;}
        HorizontalLayout{height:32px;spacing:4px;
          Chip{width:76px;active:true;label:root.vi?"Chi tiết":"Details";hit=>{root.apply("detail");}}
          Chip{width:80px;label:root.vi?"Biến đổi":"Transform";active:root.tools;hit=>{root.tools=!root.tools;}}
          Chip{width:91px;label:root.collecting?(root.vi?"Gộp ngay":"Finish"):(root.vi?"Gom bản sao":"Collect");active:root.collecting;hit=>{root.action("collect",0);}}
          Chip{width:72px;label:(root.vi?(root.can-paste?"Dán ":"Chép "):"Next ")+root.queued;active:root.queued>0;hit=>{root.action("next",0);}}
          Chip{width:54px;label:root.vi?"Gộp":"Merge";hit=>{root.action("merge",0);}}
          Chip{width:76px;label:root.vi?"Bỏ chọn":"Reset";hit=>{root.action("reset",0);}}
        }
        HorizontalLayout{spacing:4px;height:32px;
            Text{height:32px;vertical-alignment:center;color:#a6b7cd;font-size:12px;text:root.can-paste?(root.vi?"Enter  Dán   ·   Esc  Ẩn":"Enter  Paste   ·   Esc  Hide"):(root.vi?"Enter  Sao chép   ·   Esc  Ẩn":"Enter  Copy   ·   Esc  Hide");}
            if root.category==0 && !root.starred && query.text=="":Chip{width:126px;danger:true;label:root.confirm?(root.vi?"Xác nhận?":"Confirm?"):(root.vi?"Xóa chưa ghim":"Clear unpinned");hit=>{if root.confirm{root.action("clear",0);}root.confirm=!root.confirm;}}
        }
        }
    }
}
}
