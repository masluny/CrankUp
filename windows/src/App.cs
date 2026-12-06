using System;
using System.IO;
using System.Xml;
using System.Xml.Linq;
using System.Linq;
using System.Text;
using System.Collections.Generic;
using System.Reflection;
using System.Windows;
using System.Windows.Input;
using System.Windows.Markup;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Documents;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Shapes;
using System.Windows.Threading;
using Microsoft.Win32;
using Path=System.IO.Path;

[assembly: AssemblyTitle("CrankUp")]
[assembly: AssemblyDescription("Guitar effects processor for Windows x64 (ASIO)")]
[assembly: AssemblyProduct("CrankUp Guitar Effects")]
[assembly: AssemblyVersion("2.7.0.0")]
[assembly: AssemblyFileVersion("2.7.0.0")]

namespace CrankUp {
class App {
    readonly Window win; readonly bool testing; Rig rig; bool playing,changing,dirty,bypass;
    readonly DispatcherTimer timer; Native.Info info; int channel=-1,activeChannel; string clsid,deviceName;
    int outputPair=0;string endpoint="",outputLabel="ASIO 1/2";
    bool shareRequested,parallelMonitor=true;
    static readonly int[] bufferSizes={16,32,64,128,0};
    int requestedFrames=32;
    string shareEndpoint="@default",shareLabel="Windows · Default playback device",shareError;
    readonly Dictionary<int,Impulse> uploaded=new Dictionary<int,Impulse>();
    readonly string folder=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"CrankUp");
    readonly string legacyFolder=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Copperline");
    static readonly string[] rowNames={"Up","Down","Copy","Remove"};
    double holdIn=-60,holdOut=-60; DateTime lastReset=DateTime.MinValue;
    ListBox chain; Slider master;
    static readonly Dictionary<string,Brush> paints=new Dictionary<string,Brush>();
    static Brush Color(string hex){Brush result;if(paints.TryGetValue(hex,out result))return result;var b=(SolidColorBrush)new BrushConverter().ConvertFromString(hex);b.Freeze();paints[hex]=b;return b;}
    static readonly FontFamily Mono=new FontFamily("Cascadia Mono, Consolas");
    // The effect's colour square with its glyph drawn in ink.
    static Border Swatch(EffectType def,double size){
        var glyph=new System.Windows.Shapes.Path{Data=Geometry.Parse(def.Shape),Stroke=Color("#1C1B19"),StrokeThickness=Math.Max(1.3,size/20),StrokeLineJoin=PenLineJoin.Round,
            StrokeStartLineCap=PenLineCap.Round,StrokeEndLineCap=PenLineCap.Round,Stretch=Stretch.Uniform,Margin=new Thickness(size*.24)};
        return new Border{Width=size,Height=size,CornerRadius=new CornerRadius(size*.27),Background=Color(def.Color),Child=glyph,ToolTip=def.Name};
    }
    // Text in a theme colour: the key is a colour token, so it follows light and dark mode.
    // Labels and readouts use the accent; caps labels are 14 px unless a size is given.
    static TextBlock Caps(string s,string key,double size=14){
        var t=new TextBlock{Text=s.ToUpperInvariant(),FontFamily=Mono,FontSize=size,FontWeight=FontWeights.SemiBold,VerticalAlignment=VerticalAlignment.Center};
        t.SetResourceReference(TextBlock.ForegroundProperty,key);return t;
    }
    static T ReadView<T>(string name){
        using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("CrankUp."+name+".xaml"))return (T)XamlReader.Load(stream);
    }
    T Get<T>(string name) where T:FrameworkElement{return (T)win.FindName(name);}
    [System.Runtime.InteropServices.DllImport("dwmapi.dll")]static extern int DwmSetWindowAttribute(IntPtr hwnd,int attribute,ref int value,int size);
    // Windows 11 paints the title bar in the paper colour with ink text. Older systems ignore it.
    static void Chrome(Window w){w.SourceInitialized+=delegate{PaintChrome(w);};}
    static int Colorref(uint argb){return (int)(((argb>>16)&0xFF)|(argb&0xFF00)|((argb&0xFF)<<16));}
    static void PaintChrome(Window w){
        try{
            var hwnd=new WindowInteropHelper(w).Handle;if(hwnd==IntPtr.Zero)return;
            int dark=darkTheme?1:0,caption=Colorref(Token("Paper")),text=Colorref(Token("Ink")),border=Colorref(Token("Line"));
            DwmSetWindowAttribute(hwnd,20,ref dark,4);DwmSetWindowAttribute(hwnd,35,ref caption,4);
            DwmSetWindowAttribute(hwnd,36,ref text,4);DwmSetWindowAttribute(hwnd,34,ref border,4);
        }catch(Exception){}
    }
    // Light and dark values (ARGB) of every colour token; the same palette as the macOS app.
    static readonly Dictionary<string,uint[]> palette=new Dictionary<string,uint[]>{
        {"Paper",new uint[]{0xFFECE8E0,0xFF171716}},{"Surface",new uint[]{0xFFF8F6F1,0xFF1F1F1D}},{"Raised",new uint[]{0xFFFFFFFF,0xFF2A2A27}},
        {"Well",new uint[]{0xFFE4DFD5,0xFF2E2E2B}},{"Line",new uint[]{0xFFD6D0C4,0xFF363531}},{"Ink",new uint[]{0xFF1C1B19,0xFFEDEAE3}},
        {"Ink2",new uint[]{0xFF5F5B53,0xFFABA79E}},{"Ink3",new uint[]{0xFF9C968A,0xFF78756D}},{"Accent",new uint[]{0xFF0C7F79,0xFF3DBDB3}},
        {"AccentSoft",new uint[]{0xFFD4ECE9,0xFF16302E}},{"Clip",new uint[]{0xFFD3301F,0xFFF0553F}},{"OnInk",new uint[]{0xFFFBF8F3,0xFF171716}},
        {"OnAccent",new uint[]{0xFFFFFFFF,0xFF0D1F1D}},{"Disc",new uint[]{0xFFF8F6F1,0xFF2C2C29}},{"DiscEdge",new uint[]{0xFFCFC8BB,0xFF4A4943}},
        {"Thumb",new uint[]{0xFFDDD7CC,0xFF3E3D38}},{"Knob",new uint[]{0xFFFFFFFF,0xFFF2EFE9}},{"Hover",new uint[]{0x14000000,0x14FFFFFF}}};
    static bool darkTheme;
    string theme="system";
    static bool SystemDark(){
        try{using(var k=Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize")){
            var v=k==null?null:k.GetValue("AppsUseLightTheme");return v is int&&(int)v==0;}}
        catch(Exception){return false;}
    }
    static uint Token(string key){return palette[key][darkTheme?1:0];}
    // Swaps the colour tokens; every view refers to them dynamically, so nothing is rebuilt.
    void ApplyTheme(){
        darkTheme=theme=="dark"||(theme=="system"&&SystemDark());
        foreach(var entry in palette){
            uint c=entry.Value[darkTheme?1:0];
            var b=new SolidColorBrush(System.Windows.Media.Color.FromArgb((byte)(c>>24),(byte)(c>>16),(byte)(c>>8),(byte)c));b.Freeze();
            Application.Current.Resources[entry.Key]=b;
        }
        foreach(Window w in Application.Current.Windows){PaintChrome(w);MarkTheme(w);}
        foreach(var cell in Get<UniformGrid>("Dials").Children.OfType<StackPanel>())foreach(var knob in cell.Children.OfType<DialControl>())knob.InvalidateVisual();
    }
    // An info button opens its popup; while it shows, the button ignores clicks so the click that closes it does not reopen it.
    static void InfoPopup(Button button,Popup popup){
        button.Click+=delegate{popup.IsOpen=true;};
        popup.Opened+=delegate{button.IsHitTestVisible=false;button.Tag="open";};
        popup.Closed+=delegate{button.IsHitTestVisible=true;button.Tag=null;};
    }
    // Highlights the current appearance on the System / Light / Dark buttons of a window that has them (Settings).
    void MarkTheme(Window w){
        foreach(var mode in new[]{"System","Light","Dark"}){
            var b=w.FindName("Theme"+mode) as Button;if(b==null)continue;
            if(string.Equals(theme,mode,StringComparison.OrdinalIgnoreCase))b.SetResourceReference(Control.BackgroundProperty,"Well");else b.ClearValue(Control.BackgroundProperty);
        }
    }
    static TextBlock Label(string s,double size,Brush brush){return new TextBlock{Text=s,FontSize=size,Foreground=brush,VerticalAlignment=VerticalAlignment.Center};}
    static TextBlock Label(string s,double size,string key){var t=new TextBlock{Text=s,FontSize=size,VerticalAlignment=VerticalAlignment.Center};t.SetResourceReference(TextBlock.ForegroundProperty,key);return t;}
    void Click(string name,Action action){Get<Button>(name).Click+=delegate{Guard(action);};}
    void Guard(Action f){try{f();}catch(Exception e){if(testing)throw;MessageBox.Show(win,e.Message,"CrankUp",MessageBoxButton.OK,MessageBoxImage.Information);}}
    static List<KeyValuePair<string,string>> Drivers() {
        var list=new List<KeyValuePair<string,string>>();
        using(var root=Registry.LocalMachine.OpenSubKey(@"SOFTWARE\ASIO")) if(root!=null)
            foreach(string name in root.GetSubKeyNames()) using(var d=root.OpenSubKey(name)) {
                string id=Convert.ToString(d.GetValue("CLSID"));Guid parsed;
                if(Guid.TryParse(id,out parsed))list.Add(new KeyValuePair<string,string>(name,id));
            }
        return list.OrderBy(d=>d.Key.IndexOf("Focusrite USB",StringComparison.OrdinalIgnoreCase)>=0?0:1).ThenBy(d=>d.Key).ToList();
    }
    public App(bool test) {
        testing=test;
        win=ReadView<Window>("Main");Chrome(win);
        win.Height=Math.Min(win.Height,SystemParameters.WorkArea.Height);
        win.Width=Math.Min(win.Width,SystemParameters.WorkArea.Width);
        chain=Get<ListBox>("Chain");master=Get<Slider>("Volume");rig=Rig.Factory(0);
        var drivers=Drivers();
        if(drivers.Count>0){clsid=drivers[0].Value;deviceName=drivers[0].Key;}
        string recovery=null;
        if(!testing)try{
            Legacy.Migrate(legacyFolder,folder);
            string state=Path.Combine(folder,"session.crankup");if(File.Exists(state)) rig=Rig.Read(state);
            string device=Path.Combine(folder,"device.xml");
            if(File.Exists(device)) {
                var x=XElement.Load(device);string saved=(string)x.Attribute("driver");
                var match=drivers.FirstOrDefault(z=>string.Equals(z.Value,saved,StringComparison.OrdinalIgnoreCase));
                if(match.Key!=null){clsid=match.Value;deviceName=match.Key;channel=(int?)x.Attribute("input")??-1;}
                outputPair=match.Key!=null?(int?)x.Attribute("outputPair")??0:0;
                endpoint=(string)x.Attribute("endpoint")??"";
                outputLabel=(string)x.Attribute("outputLabel")??"ASIO 1/2";
                shareEndpoint=(string)x.Attribute("shareEndpoint")??shareEndpoint;
                shareLabel=(string)x.Attribute("shareLabel")??shareLabel;
                parallelMonitor=(bool?)x.Attribute("parallelMonitor")??true;
                string savedTheme=(string)x.Attribute("theme");if(savedTheme=="light"||savedTheme=="dark"||savedTheme=="system")theme=savedTheme;
                int savedBuffer=(int?)x.Attribute("buffer")??32;
                if(Array.IndexOf(bufferSizes,savedBuffer)>=0)requestedFrames=savedBuffer;
            }
        }catch(Exception){recovery="The previous session could not be read. The available settings were loaded.";}
        chain.SelectionChanged+=delegate{if(!changing)ShowEditor();};
        win.PreviewKeyDown+=(s,e)=>{if(!chain.IsKeyboardFocusWithin)return;
            if(Keyboard.Modifiers==ModifierKeys.Alt && (e.SystemKey==Key.Up || e.SystemKey==Key.Down || e.SystemKey==Key.Left || e.SystemKey==Key.Right)){
                Move(e.SystemKey==Key.Up||e.SystemKey==Key.Left?-1:1);e.Handled=true;}
            if(e.Key==Key.Delete&&Selected!=null){Remove();e.Handled=true;}};
        Click("Add",AddMenu);Click("Copy",Duplicate);Click("Remove",Remove);Click("Up",()=>Move(-1));Click("Down",()=>Move(1));
        if(testing)theme="light";
        // The description opens from the info button. While it shows, the button ignores clicks so the
        // click that closes the popup does not reopen it.
        InfoPopup(Get<Button>("About"),Get<Popup>("AboutPopup"));
        UserPreferenceChangedEventHandler follow=(s,e)=>{if(theme=="system")win.Dispatcher.BeginInvoke(new Action(ApplyTheme));};
        SystemEvents.UserPreferenceChanged+=follow;win.Closed+=delegate{SystemEvents.UserPreferenceChanged-=follow;};
        ApplyTheme();
        Click("Presets",PresetMenu);Click("Open",OpenFile);Click("Save",Save);Click("OnOff",TogglePedal);Click("Device",DeviceDialog);
        Click("Play",()=>{if(playing)Stop();else Start();});
        var share=Get<ToggleButton>("Share");
        share.Click+=delegate{Guard(()=>{
            shareRequested=share.IsChecked==true;shareError=null;
            if(playing){ApplySharing();Tick();}else Offline();
        });};
        Click("Bypass",()=>{bypass=!bypass;UpdateBypass();Publish();});
        master.ValueChanged+=delegate{Get<TextBlock>("VolumeLabel").Text=master.Value.ToString("0.0",System.Globalization.CultureInfo.InvariantCulture)+" dB";
            if(!changing){rig.Master=master.Value;Changed();}};
        timer=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(100)};
        timer.Tick+=delegate{Guard(Tick);};
        win.Closing+=delegate{timer.Stop();Native.fxClose();playing=false;
            if(!testing)try{
                Directory.CreateDirectory(folder);rig.Write(Path.Combine(folder,"session.crankup"));
                new XElement("device",new XAttribute("driver",clsid??""),new XAttribute("input",channel),new XAttribute("outputPair",outputPair),
                    new XAttribute("endpoint",endpoint),new XAttribute("outputLabel",outputLabel),
                    new XAttribute("shareEndpoint",shareEndpoint),new XAttribute("shareLabel",shareLabel),
                    new XAttribute("parallelMonitor",parallelMonitor),new XAttribute("buffer",requestedFrames),new XAttribute("theme",theme)).Save(Path.Combine(folder,"device.xml"));
            }catch(Exception e){MessageBox.Show(win,e.Message,"Saving session",MessageBoxButton.OK,MessageBoxImage.Information);}};
        Redraw(rig.Pedals.Count>1?1:0);UpdateBypass();Offline(recovery);timer.Start();
    }
    IntPtr Handle{get{return new WindowInteropHelper(win).EnsureHandle();}}
    Pedal Selected { get {int i=chain.SelectedIndex;return i>=0&&i<rig.Pedals.Count?rig.Pedals[i]:null;} }
    void Changed(){dirty=true;Title();Publish();}
    void Title(){
        var title=Get<TextBlock>("RigName");title.Text=rig.Name;title.ToolTip=rig.Name;
        Get<Ellipse>("DirtyDot").Visibility=dirty?Visibility.Visible:Visibility.Collapsed;
    }
    void Publish(){
        var active=new HashSet<int>();var specs=new Native.Spec[rig.Pedals.Count];
        for(int i=0;i<specs.Length;i++){
            var p=rig.Pedals[i];active.Add(p.Id);
            Impulse old;uploaded.TryGetValue(p.Id,out old);
            if(old!=p.IR) {
                Native.Check(Native.fxIR(p.Id,p.IR==null?null:p.IR.Data,p.IR==null?0:p.IR.Data.Length,p.IR==null?0:p.IR.Rate));
                uploaded[p.Id]=p.IR;
            }
            specs[i]=new Native.Spec{Id=p.Id,Kind=p.Kind,On=p.Enabled?1:0,A=(float)p.Values[0],B=(float)p.Values[1],
                C=p.Values.Length>2?(float)p.Values[2]:0,D=p.Values.Length>3?(float)p.Values[3]:0};
        }
        Native.Check(Native.fxGraph(specs,specs.Length,0,(float)rig.Master,bypass?1:0));
        foreach(int id in uploaded.Keys.Where(k=>!active.Contains(k)).ToArray())uploaded.Remove(id);
    }
    void Redraw(int index){
        changing=true;
        try{
            master.Value=rig.Master;Get<TextBlock>("VolumeLabel").Text=rig.Master.ToString("0.0",System.Globalization.CultureInfo.InvariantCulture)+" dB";
            chain.Items.Clear();
            for(int i=0;i<rig.Pedals.Count;i++)chain.Items.Add(Card(rig.Pedals[i],i));
            chain.SelectedIndex=rig.Pedals.Count==0?-1:Math.Max(0,Math.Min(index,rig.Pedals.Count-1));
            if(chain.SelectedItem!=null)chain.ScrollIntoView(chain.SelectedItem);
        }finally{changing=false;}
        Get<Button>("Add").IsEnabled=rig.Pedals.Count<24;
        Get<StackPanel>("Empty").Visibility=rig.Pedals.Count==0?Visibility.Visible:Visibility.Collapsed;
        Get<Grid>("EditorBody").Visibility=rig.Pedals.Count==0?Visibility.Hidden:Visibility.Visible;
        Title();ShowEditor();Publish();
    }
    // One module on the signal path: colour square, round on/off button, name, position and group.
    FrameworkElement Card(Pedal p,int position){
        var def=EffectType.All[p.Kind];double faded=p.Enabled?1:.5;
        var tile=new Grid();
        tile.RowDefinitions.Add(new RowDefinition{Height=GridLength.Auto});tile.RowDefinitions.Add(new RowDefinition());
        tile.RowDefinitions.Add(new RowDefinition{Height=GridLength.Auto});tile.RowDefinitions.Add(new RowDefinition{Height=GridLength.Auto});
        var swatch=Swatch(def,32);swatch.HorizontalAlignment=HorizontalAlignment.Left;swatch.Opacity=p.Enabled?1:.45;tile.Children.Add(swatch);
        var power=new Button{Style=(Style)win.FindResource("Power"),Tag=p.Enabled?"on":"off",HorizontalAlignment=HorizontalAlignment.Right,VerticalAlignment=VerticalAlignment.Top,
            ToolTip=p.Enabled?"Bypass this effect":"Turn this effect on"};
        System.Windows.Automation.AutomationProperties.SetName(power,def.Name+(p.Enabled?" on":" bypassed"));
        power.Click+=delegate{Guard(()=>{rig.Pedals[position].Enabled=!rig.Pedals[position].Enabled;dirty=true;Redraw(chain.SelectedIndex);});};
        tile.Children.Add(power);
        var name=Label(def.Name,13.5,"Ink");name.FontWeight=FontWeights.SemiBold;name.TextWrapping=TextWrapping.Wrap;name.MaxHeight=38;name.Opacity=faded;
        Grid.SetRow(name,2);tile.Children.Add(name);
        // Position and group share one size, weight and baseline.
        var meta=new StackPanel{Orientation=Orientation.Horizontal,Margin=new Thickness(0,4,0,0),Opacity=faded};
        var number=Caps((position+1).ToString("00"),"Accent",11);meta.Children.Add(number);
        var group=Caps(def.Group,"Accent",11);group.Margin=new Thickness(6,0,0,0);group.TextTrimming=TextTrimming.CharacterEllipsis;meta.Children.Add(group);
        Grid.SetRow(meta,3);tile.Children.Add(meta);
        System.Windows.Automation.AutomationProperties.SetName(tile,(position+1)+". "+def.Name+(p.Enabled?", on":", bypassed"));
        return tile;
    }
    void ShowEditor(){
        var p=Selected;var box=Get<StackPanel>("Editor");box.Children.Clear();var knobs=Get<UniformGrid>("Dials");knobs.Children.Clear();
        Get<ScrollViewer>("EditScroll").ScrollToTop();
        int i=chain.SelectedIndex;foreach(var name in rowNames)Get<Button>(name).IsEnabled=p!=null;
        Get<Button>("Up").IsEnabled=i>0;Get<Button>("Down").IsEnabled=i>=0&&i+1<rig.Pedals.Count;
        Get<Button>("Copy").IsEnabled=p!=null&&rig.Pedals.Count<24;
        var toggle=Get<Button>("OnOff");toggle.Visibility=p==null?Visibility.Collapsed:Visibility.Visible;
        if(p==null)return;var def=EffectType.All[p.Kind];
        Get<TextBlock>("EffectTitle").Text=def.Name;Get<TextBlock>("EffectGroup").Text=def.Group.ToUpperInvariant();
        Get<TextBlock>("Description").Text=def.About;Get<Popup>("AboutPopup").IsOpen=false;
        Get<Border>("EffectSwatch").Background=Color(def.Color);Get<System.Windows.Shapes.Path>("EffectGlyph").Data=Geometry.Parse(def.Shape);
        toggle.Content=p.Enabled?"On":"Bypassed";
        toggle.SetResourceReference(Control.BackgroundProperty,p.Enabled?"Accent":"Well");toggle.SetResourceReference(Control.BorderBrushProperty,p.Enabled?"Accent":"Line");
        toggle.SetResourceReference(Control.ForegroundProperty,p.Enabled?"Ink":"Ink2");
        toggle.HorizontalContentAlignment=p.Enabled?HorizontalAlignment.Right:HorizontalAlignment.Left;
        knobs.Columns=def.Dials.Length;
        var fine=new StackPanel();
        for(int j=0;j<def.Dials.Length;j++)AddParameter(p,j,knobs,fine);
        var details=new Expander{Header="FINE CONTROL",Content=fine,Style=(Style)win.FindResource("FineControls")};
        box.Children.Add(details);
        if(p.Kind==4){
            var heading=Caps("Impulse response","Accent");heading.Margin=new Thickness(0,16,0,0);box.Children.Add(heading);
            var ir=Label(p.IR==null?"Built-in 4×12 cabinet":p.IR.Name,12.5,"Ink");ir.FontWeight=FontWeights.Medium;ir.TextWrapping=TextWrapping.Wrap;ir.Margin=new Thickness(0,6,0,0);box.Children.Add(ir);
            var actions=new WrapPanel{Margin=new Thickness(0,8,0,0)};
            var load=new Button{Content="Load IR WAV…",MinHeight=30,Padding=new Thickness(12,0,12,0),FontSize=12};load.Click+=delegate{Guard(()=>LoadIR(p));};actions.Children.Add(load);
            if(p.IR!=null){var clear=new Button{Content="Built-in",Margin=new Thickness(6,0,0,0),MinHeight=30,FontSize=12,Style=(Style)win.FindResource("Quiet")};
                clear.Click+=delegate{p.IR=null;Changed();ShowEditor();};actions.Children.Add(clear);}
            box.Children.Add(actions);
        }
    }
    void AddParameter(Pedal pedal,int index,UniformGrid knobs,StackPanel fine){
        var d=EffectType.All[pedal.Kind].Dials[index];
        var cell=new StackPanel{Margin=new Thickness(6,0,6,0),Width=108};
        var name=Caps(d.Name,"Accent",10);
        name.Height=28;name.LineHeight=13;name.TextWrapping=TextWrapping.Wrap;name.TextAlignment=TextAlignment.Center;name.VerticalAlignment=VerticalAlignment.Bottom;name.ToolTip=d.Name;
        // Stepped choices show their name, a little smaller so "Mixolydian" fits under the knob.
        var number=new System.Windows.Documents.Run(d.Number(pedal.Values[index])){FontSize=d.Labels==null?16:14,FontWeight=FontWeights.SemiBold};number.SetResourceReference(TextElement.ForegroundProperty,"Accent");
        var readout=new TextBlock{FontFamily=Mono,TextAlignment=TextAlignment.Center,HorizontalAlignment=HorizontalAlignment.Center,Margin=new Thickness(0,8,0,0)};
        var unit=new System.Windows.Documents.Run(d.Unit.Length==0?"":" "+d.Unit){FontSize=10.5};unit.SetResourceReference(TextElement.ForegroundProperty,"Accent");
        readout.Inlines.Add(number);readout.Inlines.Add(unit);
        var slider=new Slider{Minimum=d.Log?0:d.Min,Maximum=d.Log?1:d.Max,SmallChange=d.Log?.008:d.Step,LargeChange=d.Log?.08:d.Step*10};
        Func<double,double> toSlider=v=>d.Log?Math.Log(v/d.Min)/Math.Log(d.Max/d.Min):v;
        slider.Value=toSlider(pedal.Values[index]);bool syncing=false;
        var knob=new DialControl(d,pedal.Values[index],v=>{
            pedal.Values[index]=v;number.Text=d.Number(v);
            syncing=true;try{slider.Value=toSlider(v);}finally{syncing=false;}Changed();
        });
        slider.ValueChanged+=delegate{if(syncing)return;double v=d.Log?d.Min*Math.Pow(d.Max/d.Min,slider.Value):slider.Value;
            knob.Value=d.Limit(Math.Round(v/d.Step)*d.Step);};
        slider.MouseDoubleClick+=(s,e)=>{knob.Value=d.Default;e.Handled=true;};
        slider.ToolTip="Double-click to restore the default value.";
        System.Windows.Automation.AutomationProperties.SetName(slider,d.Name);
        cell.Children.Add(name);cell.Children.Add(knob);cell.Children.Add(readout);knobs.Children.Add(cell);
        var label=Label(d.Name,12,"Ink2");label.Margin=new Thickness(0,8,0,0);fine.Children.Add(label);fine.Children.Add(slider);
    }
    void LoadIR(Pedal p){var dlg=new OpenFileDialog{Title="Cabinet impulse response",Filter="WAV impulse (*.wav)|*.wav"};if(dlg.ShowDialog(win)==true){p.IR=Impulse.Wav(dlg.FileName);Changed();ShowEditor();}}
    void EditAt(int index){dirty=true;Redraw(index);}
    void TogglePedal(){if(Selected!=null){Selected.Enabled=!Selected.Enabled;EditAt(chain.SelectedIndex);}}
    void Duplicate(){if(Selected==null||rig.Pedals.Count>=24)return;int i=chain.SelectedIndex+1;rig.Pedals.Insert(i,Selected.Duplicate());EditAt(i);}
    void Move(int step){int i=chain.SelectedIndex,j=i+step;if(i<0||j<0||j>=rig.Pedals.Count)return;var p=rig.Pedals[i];rig.Pedals.RemoveAt(i);rig.Pedals.Insert(j,p);EditAt(j);}
    void Remove(){int i=chain.SelectedIndex;if(i>=0){rig.Pedals.RemoveAt(i);EditAt(i);}}
    void Add(int k){if(rig.Pedals.Count>=24)return;int i=chain.SelectedIndex+1;rig.Pedals.Insert(i,new Pedal(k));EditAt(i);}
    void OpenMenu(string target,ContextMenu menu){menu.PlacementTarget=Get<Button>(target);menu.Placement=PlacementMode.Bottom;menu.VerticalOffset=4;menu.IsOpen=true;}
    void AddMenu(){
        var menu=new ContextMenu();
        foreach(int i in EffectType.MenuOrder){
            int k=i;var def=EffectType.All[k];
            var header=new DockPanel{MinWidth=260};
            var group=Caps(def.Group,"Accent",9.5);group.Margin=new Thickness(24,0,0,0);DockPanel.SetDock(group,Dock.Right);header.Children.Add(group);
            var swatch=Swatch(def,22);swatch.Margin=new Thickness(0,0,10,0);swatch.ToolTip=null;header.Children.Add(swatch);
            var title=Label(def.Name,13,"Ink");title.FontWeight=FontWeights.Medium;header.Children.Add(title);
            var m=new MenuItem{Header=header};System.Windows.Automation.AutomationProperties.SetName(m,def.Name);
            m.Click+=delegate{Guard(()=>Add(k));};menu.Items.Add(m);
        }
        OpenMenu("Add",menu);
    }
    void SetRig(Rig next){rig=next;dirty=false;bypass=false;UpdateBypass();Redraw(0);}
    Window Dialog(string name){
        var dialog=ReadView<Window>(name);dialog.Owner=win;Chrome(dialog);
        dialog.Width=Math.Min(dialog.Width,SystemParameters.WorkArea.Width-16);
        dialog.Height=Math.Min(dialog.Height,SystemParameters.WorkArea.Height-16);
        return dialog;
    }
    void PresetMenu(){PresetMenu(null);}
    void PresetMenu(Action<Window> onShown){
        var dialog=Dialog("PresetPicker");var banks=(ListBox)dialog.FindName("Banks");var tones=(ListBox)dialog.FindName("Tones");
        var header=(TextBlock)dialog.FindName("BankName");var use=(Button)dialog.FindName("UsePreset");
        string[] labels=FactoryPresets.Banks;
        int[][] entries=FactoryPresets.BankEntries();
        int current=Array.IndexOf(Rig.Names,rig.Name);int selected=-1;string file=null;
        banks.ItemsSource=labels;
        banks.SelectionChanged+=delegate{
            int b=banks.SelectedIndex;if(b<0)return;header.Text=labels[b].ToUpperInvariant();
            tones.Items.Clear();
            foreach(int k in entries[b]){
                var row=new StackPanel{Margin=new Thickness(2,4,2,4)};var title=Label(Rig.Names[k],14.5,"Ink");title.FontWeight=FontWeights.SemiBold;title.TextWrapping=TextWrapping.Wrap;row.Children.Add(title);
                var hint=Label(Rig.Hints[k],12,"Ink2");hint.TextWrapping=TextWrapping.Wrap;hint.Margin=new Thickness(0,4,0,0);hint.LineHeight=18;row.Children.Add(hint);
                var dots=new StackPanel{Orientation=Orientation.Horizontal,Margin=new Thickness(0,8,0,0)};
                foreach(var pedal in FactoryPresets.All[k].Kinds()){var chip=Swatch(EffectType.All[pedal],18);chip.Margin=new Thickness(0,0,4,0);dots.Children.Add(chip);}
                if(dots.Children.Count>0)row.Children.Add(dots);
                var item=new ListBoxItem{Content=row,Tag=k};System.Windows.Automation.AutomationProperties.SetName(item,Rig.Names[k]);tones.Items.Add(item);
            }
            tones.SelectedIndex=Math.Max(0,Array.IndexOf(entries[b],current));tones.ScrollIntoView(tones.SelectedItem);
        };
        Action choose=()=>{var item=tones.SelectedItem as ListBoxItem;if(item==null)return;selected=(int)item.Tag;dialog.DialogResult=true;};
        use.Click+=delegate{choose();};
        tones.MouseDoubleClick+=(s,e)=>{if(ItemsControl.ContainerFromElement(tones,e.OriginalSource as DependencyObject) is ListBoxItem){choose();e.Handled=true;}};
        ((Button)dialog.FindName("OpenFile")).Click+=delegate{
            var open=new OpenFileDialog{Filter=Legacy.OpenFilter};
            if(open.ShowDialog(dialog)==true){file=open.FileName;dialog.DialogResult=true;}
        };
        banks.SelectedIndex=Math.Max(0,Array.FindIndex(entries,a=>Array.IndexOf(a,current)>=0));
        if(onShown!=null)dialog.ContentRendered+=delegate{onShown(dialog);};
        if(dialog.ShowDialog()==true)Replace(()=>file!=null?Rig.Read(file):Rig.Factory(selected));
    }
    void OpenFile(){var open=new OpenFileDialog{Filter=Legacy.OpenFilter};if(open.ShowDialog(win)==true){string file=open.FileName;Replace(()=>Rig.Read(file));}}
    void Replace(Func<Rig> next){if(dirty && MessageBox.Show(win,"Discard the changes to the current preset?","Change preset",MessageBoxButton.YesNo,MessageBoxImage.Question)!=MessageBoxResult.Yes)return;SetRig(next());}
    void Save(){var d=new SaveFileDialog{Filter=Legacy.Filter,DefaultExt=".crankup",FileName=string.Concat(rig.Name.Split(Path.GetInvalidFileNameChars()))};
        if(d.ShowDialog(win)!=true)return;string old=rig.Name;rig.Name=Path.GetFileNameWithoutExtension(d.FileName);
        try{rig.Write(d.FileName);}catch{rig.Name=old;throw;}dirty=false;Title();}
    void UpdateBypass(){var button=Get<Button>("Bypass");button.Content=bypass?"Bypass On":"Bypass";if(bypass)button.Style=(Style)win.FindResource("InkButton");else button.ClearValue(FrameworkElement.StyleProperty);}
    void ShowSharing(){
        var button=Get<ToggleButton>("Share");bool automatic=endpoint.Length>0;
        button.IsEnabled=!automatic;button.IsChecked=automatic||shareRequested;
        button.Content=automatic?"Stream Audio · Auto":"Stream Audio";
        button.ToolTip=shareError??(automatic?"With a Windows output the guitar is already available to capture. Turn on audio sharing in your call or streaming app.":
            !shareRequested?"Share the processed guitar as the audio of the CrankUp window.":
            (playing?"Guitar for your audience → ":"Once monitoring starts, the guitar goes to → ")+shareLabel);
    }
    void ApplySharing(){
        shareError=null;
        if(endpoint.Length==0){
            try{Native.Check(Native.fxShare(shareRequested?1:0,parallelMonitor?1:0,shareEndpoint));}
            catch(InvalidOperationException ex){shareRequested=false;shareError=ex.Message;}
        }
        ShowSharing();
    }
    // The status line only appears for problems; routine readouts stay out of the way.
    void Say(string msg){
        Get<TextBlock>("Status").Text=msg??"";
        Get<FrameworkElement>("StatusArea").Visibility=string.IsNullOrEmpty(msg)?Visibility.Hidden:Visibility.Visible;
    }
    void Offline(string msg=null){var play=Get<Button>("Play");play.Content="Start Monitoring";play.Style=(Style)win.FindResource("InkButton");ShowSharing();
        Say(msg);
        holdIn=holdOut=-60;Level("In",holdIn);Level("Out",holdOut);}
    void Stop(){Native.fxClose();playing=false;Offline();}
    string[] Channels(Native.Info d){var names=new string[Math.Min(256,d.Inputs)];for(int i=0;i<names.Length;i++){var s=new StringBuilder(128);names[i]=Native.fxChannel(i,s,s.Capacity)!=0?s.ToString():"Input "+(i+1);}return names;}
    int AutoInput(string[] names){
        int i=Array.FindIndex(names,n=>n.IndexOf("inst",StringComparison.OrdinalIgnoreCase)>=0||n.IndexOf("guitar",StringComparison.OrdinalIgnoreCase)>=0);
        if(i>=0)return i;
        bool loop=names.Any(n=>n.IndexOf("loopback",StringComparison.OrdinalIgnoreCase)>=0);
        return names.Length==1||loop?0:1;
    }
    void Start(){
        if(string.IsNullOrEmpty(clsid))throw new InvalidOperationException("No ASIO x64 driver found. Install the Focusrite driver for your Scarlett Solo generation.");
        try{
            Native.Check(Native.fxAttach(clsid,Handle));Native.fxInfo(out info);
            string[] names=Channels(info);activeChannel=channel<0?AutoInput(names):channel;
            Native.Check(Native.fxPrepareSized(activeChannel,string.IsNullOrEmpty(endpoint)?outputPair:0,endpoint,requestedFrames));Native.fxInfo(out info);
            Publish();Native.Check(Native.fxStart());playing=true;ApplySharing();Say(shareError);var play=Get<Button>("Play");play.Content="Monitoring";play.Style=(Style)win.FindResource("Primary");Tick();
        }catch{Stop();throw;}
    }
    void Level(string prefix,double db){
        var bar=Get<ProgressBar>(prefix+"Meter");bar.Value=Math.Max(0,db+60);
        bar.SetResourceReference(Control.ForegroundProperty,db>=-1?"Clip":db>=-9?"Accent":"Ink");
        Get<TextBlock>(prefix+"Db").Text=(db<=-60?"−∞":db.ToString("0.0",System.Globalization.CultureInfo.InvariantCulture))+" dB";
    }
    void Tick(){
        if(!playing)return;Native.Metrics m;Native.fxMetrics(out m);
        if((m.Reset&4)!=0){Stop();Offline("The Windows output stopped responding. Choose an available device in Audio Settings and start monitoring again.");return;}
        if((m.Reset&1)!=0){Stop();if((DateTime.UtcNow-lastReset).TotalSeconds<2){Offline("The driver is changing its settings. Start monitoring again once they settle.");return;}
            lastReset=DateTime.UtcNow;Start();return;}
        if((m.Reset&2)!=0)Native.fxInfo(out info);
        if((m.Reset&8)!=0){
            Native.fxShare(0,0,null);shareRequested=false;
            shareError="The audience output was lost. ASIO monitoring continues. Choose an available output in Audio Settings.";
            ShowSharing();
        }
        holdIn=Math.Max(holdIn-4,20*Math.Log10(Math.Max(.001,m.Input)));holdOut=Math.Max(holdOut-4,20*Math.Log10(Math.Max(.001,m.Output)));
        Level("In",holdIn);Level("Out",holdOut);
        Say(shareError);
    }
    class OutputChoice {
        public int Pair;public string Endpoint,Name;
        public override string ToString(){return Name;}
    }
    List<OutputChoice> Outputs(int count){
        var choices=new List<OutputChoice>();
        for(int first=0;first+1<count;first+=2){
            var a=new StringBuilder(128);var b=new StringBuilder(128);
            string name=string.Format("ASIO {0}/{1}",first+1,first+2);
            if(Native.fxChannelName(first,0,a,a.Capacity)!=0 && Native.fxChannelName(first+1,0,b,b.Capacity)!=0)
                name+="  ·  "+a+" / "+b;
            choices.Add(new OutputChoice{Pair=first,Endpoint="",Name=name});
        }
        choices.Add(new OutputChoice{Endpoint="@default",Name="Windows · Default playback device"});
        int n=Native.fxEndpoints();
        for(int i=0;i<n;i++){
            var id=new StringBuilder(2048);var name=new StringBuilder(512);
            if(Native.fxEndpoint(i,id,id.Capacity,name,name.Capacity)!=0)
                choices.Add(new OutputChoice{Endpoint=id.ToString(),Name="Windows · "+name});
        }
        return choices;
    }
    void DeviceDialog(){DeviceDialog(null);}
    void DeviceDialog(Action<Window> onShown){
        bool resume=playing;if(playing)Stop();
        var drivers=Drivers();int index=drivers.FindIndex(d=>string.Equals(d.Value,clsid,StringComparison.OrdinalIgnoreCase));
        var dialog=Dialog("AudioSettings");
        foreach(var mode in new[]{"System","Light","Dark"}){string m=mode.ToLowerInvariant();
            ((Button)dialog.FindName("Theme"+mode)).Click+=delegate{theme=m;ApplyTheme();};}
        MarkTheme(dialog);
        InfoPopup((Button)dialog.FindName("RouteInfo"),(Popup)dialog.FindName("RoutePopup"));
        var dev=(ComboBox)dialog.FindName("Driver");var ins=(ComboBox)dialog.FindName("Input");var output=(ComboBox)dialog.FindName("Output");
        var shareOut=(ComboBox)dialog.FindName("ShareOutput");var parallel=(CheckBox)dialog.FindName("Parallel");
        var buffer=(ComboBox)dialog.FindName("Buffer");
        buffer.ItemsSource=new[]{"16 samples","32 samples","64 samples","128 samples","From the driver panel"};
        buffer.SelectedIndex=Array.IndexOf(bufferSizes,requestedFrames);
        ((Button)dialog.FindName("FastMonitor")).Click+=delegate{
            var current=output.SelectedItem as OutputChoice;
            if(current==null||current.Endpoint.Length>0)output.SelectedItem=output.Items.Cast<OutputChoice>().FirstOrDefault(v=>v.Endpoint.Length==0);
            buffer.SelectedIndex=Array.IndexOf(bufferSizes,32);parallel.IsChecked=true;
        };
        var shareOptions=(StackPanel)dialog.FindName("ShareOptions");var shareHint=(TextBlock)dialog.FindName("ShareHint");
        parallel.IsChecked=parallelMonitor;
        var panel=(Button)dialog.FindName("Panel");var apply=(Button)dialog.FindName("Apply");
        var note=(TextBlock)dialog.FindName("Info");var hint=(TextBlock)dialog.FindName("RouteHint");
        dev.ItemsSource=drivers.Select(d=>d.Key).ToArray();
        Action describeShare=()=>{
            var pick=output.SelectedItem as OutputChoice;bool auto=pick!=null&&pick.Endpoint.Length>0;
            shareOptions.Visibility=auto?Visibility.Collapsed:Visibility.Visible;
            shareHint.Text=auto?"The selected Windows output already carries the processed guitar. Turn on audio when you share the CrankUp window.":
                parallel.IsChecked==true?"Plug your headphones into the Solo. For the stream, pick a separate device or a virtual cable so you don't hear the guitar twice.":
                "With the switch on you hear the guitar through the selected Windows output, which may add latency.";
        };
        parallel.Checked+=delegate{describeShare();};parallel.Unchecked+=delegate{describeShare();};
        output.SelectionChanged+=delegate{var pick=output.SelectedItem as OutputChoice;
            describeShare();
            hint.Text=pick!=null&&pick.Endpoint.Length>0?"The guitar comes in through ASIO and the processed signal goes to the selected Windows device. A separate output needs extra buffering.":
                "Plug your headphones into the Solo and turn off Direct Monitor to hear the effects. Start at 32 samples; choose 64 if you hear crackles.";};
        bool attached=false;
        Action<int,int,string> refresh=delegate(int desired,int pair,string target){
            Native.fxClose();attached=false;
            int ix=dev.SelectedIndex,outCount=2;var channels=new List<string>{"Automatic (Scarlett Solo)"};
            if(ix>=0)try{
                Native.Check(Native.fxAttach(drivers[ix].Value,Handle));attached=true;Native.Info inf;Native.fxInfo(out inf);
                outCount=Math.Min(256,inf.Outputs);
                var names=Channels(inf);for(int j=0;j<names.Length;j++)channels.Add((j+1)+"   ·   "+names[j]);
                note.Text=string.Format(System.Globalization.CultureInfo.InvariantCulture,"ASIO panel setting · {0:0.#} kHz / {1} samples.",inf.Rate/1000,inf.Frames);
            }catch(Exception ex){note.Text=ex.Message;}
            else note.Text="Install the Focusrite USB ASIO driver for your Scarlett model.";
            if(channels.Count==1){channels.Add("1   ·   Input 1");channels.Add("2   ·   Input 2");}
            ins.ItemsSource=channels;ins.SelectedIndex=Math.Max(0,Math.Min(desired+1,channels.Count-1));panel.IsEnabled=attached;apply.IsEnabled=ix>=0;
            var choices=Outputs(outCount);output.ItemsSource=choices;
            var previousShare=shareOut.SelectedItem as OutputChoice;
            string audienceTarget=previousShare==null?shareEndpoint:previousShare.Endpoint;
            var destinations=choices.Where(v=>v.Endpoint.Length>0).ToList();
            shareOut.ItemsSource=destinations;shareOut.SelectedIndex=destinations.FindIndex(v=>v.Endpoint==audienceTarget);
            int chosen=choices.FindIndex(v=>v.Endpoint==target&&(target.Length>0||v.Pair==pair));
            output.SelectedIndex=chosen;
            if(chosen<0)note.Text+="  The saved output is unavailable. Choose another one from the list.";
        };
        dev.SelectedIndex=index>=0?index:drivers.Count>0?0:-1;refresh(channel,outputPair,endpoint);
        dev.SelectionChanged+=delegate{var pick=output.SelectedItem as OutputChoice;refresh(-1,0,pick==null?"":pick.Endpoint);};
        panel.Click+=delegate{Guard(()=>{int selected=ins.SelectedIndex-1;var pick=output.SelectedItem as OutputChoice;
            Native.Check(Native.fxPanel());refresh(selected,pick==null?0:pick.Pair,pick==null?"":pick.Endpoint);});};
        apply.Click+=delegate{int i=dev.SelectedIndex;var pick=output.SelectedItem as OutputChoice;
            if(i<0||pick==null){note.Text="Choose an available driver and audio output.";return;}
            var audience=shareOut.SelectedItem as OutputChoice;
            if(pick.Endpoint.Length==0&&audience==null){shareHint.Text="The saved audience output is unavailable. Choose another one from the list.";return;}
            if(audience!=null){shareEndpoint=audience.Endpoint;shareLabel=audience.Name;}
            parallelMonitor=parallel.IsChecked==true;requestedFrames=bufferSizes[buffer.SelectedIndex];shareError=null;
            clsid=drivers[i].Value;deviceName=drivers[i].Key;channel=ins.SelectedIndex-1;
            outputPair=pick.Pair;endpoint=pick.Endpoint;outputLabel=pick.Name;dialog.DialogResult=true;};
        if(onShown!=null)dialog.ContentRendered+=delegate{onShown(dialog);};
        try{dialog.ShowDialog();}finally{Native.fxClose();if(resume)Start();else Offline();}
    }
    // Presets opened from Explorer. While a CrankUp window is open, a second CrankUp.exe started with a file
    // passes the path over this per-user pipe and exits, so the open window loads it and keeps the ASIO driver.
    static readonly string Handoff="CrankUp.Open."+System.Security.Principal.WindowsIdentity.GetCurrent().User.Value+"."+System.Diagnostics.Process.GetCurrentProcess().SessionId;
    [System.Runtime.InteropServices.DllImport("user32.dll")]static extern bool AllowSetForegroundWindow(int processId);
    static bool Forward(string path){
        try{using(var pipe=new System.IO.Pipes.NamedPipeClientStream(".",Handoff,System.IO.Pipes.PipeDirection.Out)){
            pipe.Connect(300);AllowSetForegroundWindow(-1);
            var bytes=Encoding.UTF8.GetBytes(path);pipe.Write(bytes,0,bytes.Length);return true;}}
        catch(Exception){return false;}
    }
    void Listen(){
        new System.Threading.Thread(()=>{
            while(true){
                try{using(var pipe=new System.IO.Pipes.NamedPipeServerStream(Handoff,System.IO.Pipes.PipeDirection.In,1)){
                    pipe.WaitForConnection();
                    string path;using(var reader=new StreamReader(pipe,Encoding.UTF8))path=reader.ReadToEnd();
                    if(path.Length>0&&path.Length<4096)win.Dispatcher.BeginInvoke(new Action(()=>OpenPath(path)));
                }}
                // Another CrankUp window already listens; try again in case it closes.
                catch(Exception){System.Threading.Thread.Sleep(2000);}
            }
        }){IsBackground=true,Name="Preset handoff"}.Start();
    }
    void OpenPath(string path){
        if(win.WindowState==WindowState.Minimized)win.WindowState=WindowState.Normal;
        win.Activate();Guard(()=>Replace(()=>Rig.Read(path)));
    }
    public void Run(string preset){Listen();if(preset!=null)win.ContentRendered+=delegate{OpenPath(preset);};Application.Current.Run(win);}
    // scale 0 uses the screen DPI; 2 renders at 192 DPI for documentation images.
    static void Picture(Window window,string path,double scale=0){
        window.UpdateLayout();var root=(FrameworkElement)window.Content;
        // Include content margins and the window background, excluding native chrome.
        var size=System.Windows.Media.VisualTreeHelper.GetDpi(root);var margin=root.Margin;
        double width=root.ActualWidth+margin.Left+margin.Right,height=root.ActualHeight+margin.Top+margin.Bottom;
        double sx=scale>0?scale:size.DpiScaleX,sy=scale>0?scale:size.DpiScaleY;
        var bmp=new RenderTargetBitmap((int)Math.Ceiling(width*sx),(int)Math.Ceiling(height*sy),96*sx,96*sy,PixelFormats.Pbgra32);
        var background=new DrawingVisual();using(var dc=background.RenderOpen()){dc.DrawRectangle(window.Background,null,new Rect(0,0,width,height));}
        bmp.Render(background);bmp.Render(root);var png=new PngBitmapEncoder();png.Frames.Add(BitmapFrame.Create(bmp));using(var f=File.Create(path))png.Save(f);
    }
    static void Press(Button button){button.RaiseEvent(new RoutedEventArgs(Button.ClickEvent,button));}
    // Let pending resize, layout and render work run, as it would between frames for a user.
    void Settle(){win.UpdateLayout();win.Dispatcher.Invoke(DispatcherPriority.Background,new Action(()=>{}));win.UpdateLayout();}
    void TitleFits(){
        var title=Get<TextBlock>("EffectTitle");
        var text=new FormattedText(title.Text,System.Globalization.CultureInfo.CurrentUICulture,FlowDirection.LeftToRight,
            new Typeface(title.FontFamily,title.FontStyle,title.FontWeight,title.FontStretch),title.FontSize,Brushes.Black,
            VisualTreeHelper.GetDpi(title).PixelsPerDip);
        // A stale parent can arrange the title in a narrower slot and clip it without an ellipsis.
        double slot=LayoutInformation.GetLayoutSlot(title).Width-title.Margin.Left-title.Margin.Right;
        if(Math.Min(title.ActualWidth,slot)+0.5<text.WidthIncludingTrailingWhitespace)throw new Exception("Editor title trimmed: "+title.Text);
    }
    void VerifyLayout(){
        win.UpdateLayout();
        var root=(FrameworkElement)win.Content;var rack=Get<Border>("RackPanel");var editor=Get<Border>("EditPanel");
        var a=rack.TranslatePoint(new Point(0,0),root);var b=editor.TranslatePoint(new Point(0,0),root);
        // Signal path above the editor, both 28 px from the window edges, 14 px apart.
        if(Math.Abs(a.X-28)>1||Math.Abs(b.X-28)>1||Math.Abs(rack.ActualWidth-editor.ActualWidth)>1||Math.Abs(root.ActualWidth-a.X-rack.ActualWidth-28)>1||
           Math.Abs(b.Y-a.Y-rack.ActualHeight-14)>1||editor.ActualHeight<190)
            throw new Exception("Panel alignment");
        var first=Get<Button>("Up");var next=Get<Button>("Down");
        if(Math.Abs(next.TranslatePoint(new Point(0,0),first).X-first.ActualWidth-6)>1)throw new Exception("Action spacing");
        foreach(string name in new[]{"Play","Share","Device","Save","Add","Down","Copy","Remove","Bypass","Volume","About","OnOff"}){
            var item=Get<FrameworkElement>(name);var pt=item.TranslatePoint(new Point(0,0),root);
            if(item.ActualWidth<12||pt.X<0||pt.Y<0||pt.X+item.ActualWidth>root.ActualWidth+1||pt.Y+item.ActualHeight>root.ActualHeight+1)
                throw new Exception("Control outside layout: "+name);
        }
    }
    public void Smoke(string screenshot) {
        win.Show();win.UpdateLayout();double w=win.Width,h=win.Height;VerifyLayout();Picture(win,screenshot);
        var share=Get<ToggleButton>("Share");
        if(share.IsChecked!=false||!share.IsEnabled)throw new Exception("Initial sharing control");
        foreach(bool requested in new[]{true,false}){
            share.IsChecked=requested;share.RaiseEvent(new RoutedEventArgs(ButtonBase.ClickEvent,share));
            if(shareRequested!=requested)throw new Exception("Share control ignored");
        }
        endpoint="@default";ShowSharing();
        if(share.IsEnabled||share.IsChecked!=true)throw new Exception("Windows capture already available");
        endpoint="";ShowSharing();
        win.Width=win.MinWidth;win.Height=win.MinHeight;VerifyLayout();Picture(win,screenshot+".compact.png");
        win.Width=1280;win.Height=820;VerifyLayout();win.Width=w;win.Height=h;win.UpdateLayout();
        var knob=((StackPanel)Get<UniformGrid>("Dials").Children[0]).Children.OfType<DialControl>().Single();
        var fine=(Expander)Get<StackPanel>("Editor").Children[0];fine.IsExpanded=true;win.UpdateLayout();
        var slider=((StackPanel)fine.Content).Children.OfType<Slider>().First();
        knob.Value=18; if(Math.Abs(Selected.Values[0]-18)>.001||Math.Abs(slider.Value-18)>.001)throw new Exception("Knob to model/slider");
        slider.Value=14; if(Math.Abs(knob.Value-14)>.001||Math.Abs(Selected.Values[0]-14)>.001)throw new Exception("Slider to model/knob");
        var tone=((StackPanel)Get<UniformGrid>("Dials").Children[1]).Children.OfType<DialControl>().Single();
        ((StackPanel)fine.Content).Children.OfType<Slider>().ElementAt(1).Value=.5;
        if(Math.Abs(tone.Value-2450)>.01)throw new Exception("Log-frequency control");
        var key=new KeyEventArgs(Keyboard.PrimaryDevice,PresentationSource.FromVisual(knob),Environment.TickCount,Key.Right){RoutedEvent=Keyboard.PreviewKeyDownEvent};
        knob.RaiseEvent(key);if(Math.Abs(knob.Value-14.5)>.001)throw new Exception("Keyboard adjustment");
        Press(Get<Button>("Bypass"));if(!bypass)throw new Exception("Bypass action");Press(Get<Button>("Bypass"));
        SetRig(Rig.Factory(0));
        PresetMenu(dialog=>{
            var banks=(ListBox)dialog.FindName("Banks");var tones=(ListBox)dialog.FindName("Tones");
            var expected=FactoryPresets.BankEntries();
            for(int b=0;b<banks.Items.Count;b++){
                banks.SelectedIndex=b;
                if(!tones.Items.Cast<ListBoxItem>().Select(item=>(int)item.Tag).SequenceEqual(expected[b]))
                    throw new Exception("Incorrect entries in factory bank");
            }
            banks.SelectedIndex=1;tones.SelectedIndex=1;dialog.UpdateLayout();Picture(dialog,screenshot+".presets.png");
            if(tones.Items.Count!=FactoryPresets.BankEntries()[1].Length)throw new Exception("Preset bank");
            Press((Button)dialog.FindName("UsePreset"));});
        if(rig.Name!=Rig.Names[10])throw new Exception("Preset picker selection");
        DeviceDialog(dialog=>{
            var outputs=(ComboBox)dialog.FindName("Output");var inputs=(ComboBox)dialog.FindName("Input");
            if(outputs.Items.Count<2)throw new Exception("Output picker");
            var destinations=(ComboBox)dialog.FindName("ShareOutput");
            var shareOptions=(StackPanel)dialog.FindName("ShareOptions");
            var parallel=(CheckBox)dialog.FindName("Parallel");
            if(destinations.Items.Count<1||destinations.SelectedIndex!=0||shareOptions.Visibility!=Visibility.Visible)
                throw new Exception("ASIO audience routing options");
            parallel.IsChecked=true;parallel.IsChecked=false;
            outputs.SelectedItem=outputs.Items.Cast<OutputChoice>().First(v=>v.Endpoint=="@default");
            if(shareOptions.Visibility!=Visibility.Collapsed)throw new Exception("Duplicate Windows audio option");
            var buffer=(ComboBox)dialog.FindName("Buffer");buffer.SelectedIndex=3;
            int savedInput=inputs.SelectedIndex;
            Press((Button)dialog.FindName("FastMonitor"));
            if(((OutputChoice)outputs.SelectedItem).Endpoint!=""||bufferSizes[buffer.SelectedIndex]!=32||
               parallel.IsChecked!=true||inputs.SelectedIndex!=savedInput||shareOptions.Visibility!=Visibility.Visible)
                throw new Exception("Fast monitoring shortcut");
            outputs.SelectedIndex=1;if(inputs.Items.Count>=3)inputs.SelectedIndex=2;
            var routePopup=(Popup)dialog.FindName("RoutePopup");Press((Button)dialog.FindName("RouteInfo"));
            if(!routePopup.IsOpen||string.IsNullOrEmpty(((TextBlock)dialog.FindName("RouteHint")).Text))throw new Exception("Routing tip");
            routePopup.IsOpen=false;
            Press((Button)dialog.FindName("ThemeDark"));
            if(theme!="dark"||!darkTheme||!ReferenceEquals(((Button)dialog.FindName("ThemeDark")).Background,Application.Current.Resources["Well"]))throw new Exception("Dark appearance button");
            dialog.UpdateLayout();Picture(dialog,screenshot+".settings-dark.png");
            Press((Button)dialog.FindName("ThemeLight"));if(theme!="light"||darkTheme)throw new Exception("Light appearance button");
            dialog.UpdateLayout();Picture(dialog,screenshot+".settings.png");
            if(((Button)dialog.FindName("Apply")).IsEnabled)Press((Button)dialog.FindName("Apply"));else dialog.DialogResult=false;
        });
        SetRig(Rig.Factory(4));Add(3);Add(4);Duplicate();Move(-1);TogglePedal();Remove();
        if(rig.Pedals.Count!=2||rig.Pedals[1].Kind!=4)throw new Exception("Chain edit failed");
        for(int i=0;i<EffectType.All.Length;i++)Add(i);
        for(int i=0;i<rig.Pedals.Count;i++){chain.SelectedIndex=i;win.UpdateLayout();}
        while(rig.Pedals.Count<24)Add(8);Add(0);if(rig.Pedals.Count!=24)throw new Exception("Chain limit");
        foreach(int i in Enumerable.Range(0,Rig.Names.Length)){SetRig(Rig.Factory(i));if(chain.Items.Count!=rig.Pedals.Count)throw new Exception("Preset mismatch");}
        var routes=Outputs(4);if(!routes.Any(r=>r.Pair==2&&r.Endpoint=="")||!routes.Any(r=>r.Endpoint=="@default"))throw new Exception("Output choices");
        // A 2.0 tone with a four-knob pedal selected.
        SetRig(Rig.Factory(Array.IndexOf(Rig.Names,"Lamp Smoke")));chain.SelectedIndex=1;win.UpdateLayout();
        if(Selected.Kind!=10||Get<UniformGrid>("Dials").Children.Count!=4)throw new Exception("Four-knob pedal");
        VerifyLayout();Picture(win,screenshot+".fuzz.png");
        // The round button on a tile bypasses that module without changing the selection.
        Func<Button> power=()=>((Grid)chain.Items[0]).Children.OfType<Button>().Single();
        Press(power());if(rig.Pedals[0].Enabled||chain.SelectedIndex!=1)throw new Exception("Tile power button");
        Press(power());if(!rig.Pedals[0].Enabled)throw new Exception("Tile power button restore");
        // Dark appearance: same layout, every colour token swapped.
        theme="dark";ApplyTheme();win.UpdateLayout();
        if(((SolidColorBrush)Application.Current.Resources["Paper"]).Color!=System.Windows.Media.Color.FromRgb(0x17,0x17,0x16))throw new Exception("Dark palette");
        VerifyLayout();Picture(win,screenshot+".dark.png");
        theme="light";ApplyTheme();
        // The info button shows the description of the selected effect and closes on the next selection.
        var aboutPopup=Get<Popup>("AboutPopup");Press(Get<Button>("About"));
        if(!aboutPopup.IsOpen||Get<TextBlock>("Description").Text!=EffectType.All[Selected.Kind].About)throw new Exception("Effect description");
        chain.SelectedIndex=0;win.UpdateLayout();if(aboutPopup.IsOpen)throw new Exception("Description stays open on another effect");
        chain.SelectedIndex=1;
        // A preset opened from Explorer while the window is open arrives over the handoff pipe.
        SetRig(Rig.Factory(0));Listen();System.Threading.Thread.Sleep(200);
        string handed=Path.Combine(Path.GetTempPath(),"CrankUp handoff "+Guid.NewGuid().ToString("N")+".crankup");
        var sample=Rig.Factory(Array.IndexOf(Rig.Names,"Thrash Rhythm"));sample.Name="Handoff Test";sample.Write(handed);
        try{
            if(!Forward(handed))throw new Exception("Preset handoff: nothing listens");
            for(int i=0;i<100&&rig.Name!="Handoff Test";i++){Settle();System.Threading.Thread.Sleep(50);}
            if(rig.Name!="Handoff Test"||rig.Pedals.Count!=sample.Pedals.Count)throw new Exception("Preset handoff");
        }finally{File.Delete(handed);}
        // Documentation images: Thrash Rhythm with Distortion selected, full size at 2x, both appearances.
        SetRig(Rig.Factory(Array.IndexOf(Rig.Names,"Thrash Rhythm")));chain.SelectedIndex=1;
        win.Width=1236;win.Height=839;Settle();TitleFits();Picture(win,screenshot+".showcase.png",2);
        theme="dark";ApplyTheme();Settle();TitleFits();Picture(win,screenshot+".showcase-dark.png",2);
        theme="light";ApplyTheme();
        win.Close();
    }
    [STAThread] public static int Main(string[] args){
        bool smoke=args.Length==2&&args[0]=="--ui-test";
        // Explorer passes a preset as the only argument; a CrankUp window that is already open takes it over.
        string preset=!smoke&&args.Length==1&&File.Exists(args[0])?Path.GetFullPath(args[0]):null;
        if(preset!=null&&Forward(preset))return 0;
        try{var app=new Application();app.Resources=ReadView<ResourceDictionary>("Theme");
            var ui=new App(smoke);if(smoke)ui.Smoke(args[1]);else ui.Run(preset);return 0;}
        catch(Exception e){if(smoke)File.WriteAllText(args[1]+".log",e.ToString());else MessageBox.Show(e.Message,"CrankUp",MessageBoxButton.OK,MessageBoxImage.Error);return 1;}
    }
}
}
