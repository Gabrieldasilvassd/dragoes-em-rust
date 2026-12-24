// Launcher de Eldravar: baixa os mods, prepara o perfil e abre o launcher oficial do Minecraft (é nele que a pessoa entra na conta).
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Net.Sockets;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Threading;
using System.Web.Script.Serialization;
using System.Windows.Forms;
using Microsoft.Win32;
[assembly: AssemblyTitle("Eldravar - Reinos de Dragões")]
[assembly: AssemblyVersion("1.0.0.0")]

class Item { public string Caminho, Sha, Url; public long Tamanho; }
class Aviso : Exception { public Aviso(string m) : base(m) { } }

static class Pacote {
    const string Lista = "https://raw.githubusercontent.com/Gabrieldasilvassd/dragoes-em-rust/main/launcher/pacote.txt";
    public const string Versao = "Eldravar-26.3";
    public static string Pasta(string mc, string n) { var d = Path.Combine(mc, "eldravar", n); Directory.CreateDirectory(d); return d; }
    public static byte[] Recurso(string n) { using (var s = Assembly.GetExecutingAssembly().GetManifestResourceStream(n)) using (var m = new MemoryStream()) { s.CopyTo(m); return m.ToArray(); } }
    static string Texto(string n) { return Encoding.UTF8.GetString(Recurso(n)).Trim('\uFEFF', '\r', '\n', ' '); }
    public static string Endereco { get { return Texto("endereco.txt"); } }
    static string Sha(Stream s) { using (var h = SHA512.Create()) return BitConverter.ToString(h.ComputeHash(s)).Replace("-", "").ToLowerInvariant(); }
    static string ShaArq(string p) { using (var f = File.OpenRead(p)) return Sha(f); }

    // A lista vem da internet: só aceita arquivos nas duas pastas do jogo e sites conhecidos.
    public static List<Item> Ler(string t) {
        var r = new List<Item>();
        foreach (var l in t.Split('\n').Select(x => x.Trim()).Where(x => x != "" && x[0] != '#')) {
            var c = l.Split('|'); if (c.Length != 4) throw new InvalidDataException("linha inválida na lista");
            var p = c[0].Split('/'); Uri u = null;
            bool pasta = p.Length == 2 && (p[0] == "mods" && p[1].EndsWith(".jar") || (p[0] == "resourcepacks" || p[0] == "shaderpacks") && p[1].EndsWith(".zip")) && p[1].IndexOfAny(Path.GetInvalidFileNameChars()) < 0;
            bool site = c[3] == "interno" || Uri.TryCreate(c[3], UriKind.Absolute, out u) && u.Scheme == "https" && (u.Host == "cdn.modrinth.com" || DoProjeto(u));
            if (!pasta || !site || c[1].Length != 128) throw new InvalidDataException("item recusado: " + c[0]);
            r.Add(new Item { Caminho = c[0], Sha = c[1].ToLowerInvariant(), Tamanho = long.Parse(c[2]), Url = c[3] });
        }
        if (r.Count == 0) throw new InvalidDataException("lista vazia"); return r;
    }
    static HttpWebRequest Pedido(string u) { var q = (HttpWebRequest)WebRequest.Create(u); q.UserAgent = "EldravarLauncher/1.0"; q.Timeout = 15000; q.ReadWriteTimeout = 30000; return q; }
    static string Remota() { using (var r = Pedido(Lista).GetResponse()) using (var s = new StreamReader(r.GetResponseStream(), Encoding.UTF8)) return s.ReadToEnd(); }
    // Linha "#launcher|versão|sha512|bytes|endereço": devolve o item só quando é mais novo que este programa.
    public static Item Novo(string t, Version minha) {
        var l = t.Split('\n').Select(x => x.Trim()).FirstOrDefault(x => x.StartsWith("#launcher|")); if (l == null) return null;
        var c = l.Split('|'); Version v; Uri u; long n;
        if (c.Length != 5 || !Version.TryParse(c[1], out v) || v <= minha || c[2].Length != 128 || !long.TryParse(c[3], out n) || !Uri.TryCreate(c[4], UriKind.Absolute, out u) || !DoProjeto(u)) return null;
        return new Item { Caminho = "launcher", Sha = c[2].ToLowerInvariant(), Tamanho = n, Url = c[4] };
    }
    static bool DoProjeto(Uri u) { return u.Scheme == "https" && u.Host == "github.com" && u.AbsolutePath.StartsWith("/Gabrieldasilvassd/dragoes-em-rust/releases/"); }
    // Baixa o instalador novo, se houver. Sem internet ou sem novidade, devolve null e a vida segue.
    public static string BaixarNovo(Action<string, double> diz) {
        try {
            var i = Novo(Remota(), Assembly.GetExecutingAssembly().GetName().Version); if (i == null) return null;
            var p = Path.Combine(Path.GetTempPath(), "Eldravar-" + Guid.NewGuid().ToString("N") + ".exe"); Baixar(i, p, g => diz("Atualizando o launcher", (double)g / i.Tamanho));
            if (ShaArq(p) == i.Sha) return p; File.Delete(p); return null;
        } catch (Exception) { return null; }
    }
    static void Baixar(Item i, string tmp, Action<long> anda) {
        using (var r = Pedido(i.Url).GetResponse()) using (var s = r.GetResponseStream()) using (var f = File.Create(tmp)) {
            var b = new byte[81920]; int n; long g = 0;
            while ((n = s.Read(b, 0, b.Length)) > 0) { f.Write(b, 0, n); g += n; if (g > i.Tamanho) throw new IOException("arquivo maior que o esperado"); anda(g); }
        }
    }
    static List<Item> Itens() {
        try { return Ler(Remota()); }
        catch (Exception) { return Ler(Texto("pacote.txt")); } // sem lista nova: usa a que veio no programa
    }
    static string Alvo(string mc, Item i) { return Path.Combine(mc, "eldravar", i.Caminho.Replace('/', '\\')); }
    static void Colocar(string mc, Item i, Action<string, long> diz) {
        var alvo = Alvo(mc, i); Directory.CreateDirectory(Path.GetDirectoryName(alvo));
        var nome = Path.GetFileNameWithoutExtension(alvo); diz("Conferindo " + nome, 0);
        if (File.Exists(alvo) && ShaArq(alvo) == i.Sha) return;
        var tmp = alvo + ".parte"; var meu = Recurso("companion.jar"); // o que já veio no programa não precisa ser baixado
        if (i.Url == "interno" || Sha(new MemoryStream(meu)) == i.Sha) File.WriteAllBytes(tmp, meu);
        else for (int t = 1; ; t++) try {
            Baixar(i, tmp, g => diz("Baixando " + nome, g)); break;
        } catch (Exception e) { if (t == 3) throw new Aviso("Não consegui baixar " + nome + ". Confira sua internet e tente de novo.\n(" + e.Message + ")"); Thread.Sleep(1500); }
        if (ShaArq(tmp) != i.Sha) { File.Delete(tmp); throw new Aviso(i.Url == "interno" ? "Existe um launcher mais novo de Eldravar. Baixe a versão nova para continuar." : "O arquivo " + nome + " chegou diferente do original. Tente de novo."); }
        try { if (File.Exists(alvo)) File.Delete(alvo); File.Move(tmp, alvo); } catch (IOException) { throw new Aviso("O Minecraft está aberto. Feche o jogo e tente de novo."); }
    }
    public static void Instalar(string mc, Action<string, double> diz) {
        var jogo = Path.Combine(mc, "eldravar"); diz("Lendo a lista de mods...", 0);
        var itens = Itens(); long total = itens.Sum(i => i.Tamanho), feito = 0;
        foreach (var i in itens) {
            if (!i.Caminho.StartsWith("shaderpacks/") || File.Exists(Alvo(mc, i))) Colocar(mc, i, (t, g) => diz(t, (double)(feito + g) / total)); // shader só entra se a pessoa pediu
            feito += i.Tamanho;
        }
        // Tira só o que este launcher instalou antes e saiu da lista; mods da própria pessoa ficam.
        var reg = Path.Combine(jogo, "instalados.txt"); var novos = itens.Select(i => i.Caminho).ToArray();
        if (File.Exists(reg)) foreach (var v in File.ReadAllLines(reg).Except(novos).Where(v => !v.Contains("..") && (v.StartsWith("mods/") || v.StartsWith("resourcepacks/") || v.StartsWith("shaderpacks/")))) { var p = Path.Combine(jogo, v.Replace('/', '\\')); if (File.Exists(p)) File.Delete(p); }
        File.WriteAllLines(reg, novos);
        diz("Preparando o jogo...", 1);
        var pv = Path.Combine(mc, "versions", Versao); Directory.CreateDirectory(pv);
        File.WriteAllText(Path.Combine(pv, Versao + ".json"), Texto("versao.json").Replace("@ENDERECO@", Endereco));
        var op = Path.Combine(jogo, "options.txt");
        if (!File.Exists(op)) File.WriteAllText(op, "lang:pt_br\nresourcePacks:[\"vanilla\"" + string.Concat(itens.Where(i => i.Caminho.StartsWith("resourcepacks/")).Select(i => ",\"file/" + i.Caminho.Substring(14) + "\"")) + "]\n");
        var sv = Path.Combine(jogo, "servers.dat"); if (!File.Exists(sv)) File.WriteAllBytes(sv, Servidores());
    }
    // Shaders oferecidos na aba: nome, começo do arquivo no pacote, explicação. O primeiro é o recomendado.
    public static readonly string[][] Shaders = { new[] { "MakeUp", "MakeUp", "Leve: luz e água bonitas" }, new[] { "Complementary", "Complementary", "Mais bonito, pede placa melhor" } };
    static string Iris(string mc) { return Path.Combine(mc, "eldravar", "config", "iris.properties"); }
    static string[] Linhas(string mc) { return File.Exists(Iris(mc)) ? File.ReadAllLines(Iris(mc)) : new string[0]; }
    // Só mexe em duas linhas do Iris; o resto da configuração fica como a pessoa deixou.
    public static string ShaderAtual(string mc) {
        var l = Linhas(mc); var n = (l.FirstOrDefault(x => x.StartsWith("shaderPack=")) ?? "shaderPack=").Substring(11); if (n == "" || !l.Contains("enableShaders=true")) return "";
        var s = Shaders.FirstOrDefault(x => n.StartsWith(x[1])); return s == null ? n : s[0];
    }
    public static bool TemShader(string mc, int n) { var d = Path.Combine(mc, "eldravar", "shaderpacks"); return Directory.Exists(d) && Directory.GetFiles(d, Shaders[n][1] + "*.zip").Length > 0; }
    public static void LigarShader(string mc, int n, Action<string, double> diz) { // n < 0 desliga
        string arq = null;
        if (n >= 0) { var i = Itens().FirstOrDefault(x => x.Caminho.StartsWith("shaderpacks/" + Shaders[n][1])); if (i == null) throw new Aviso("Este shader não está mais no pacote."); Colocar(mc, i, (t, g) => diz(t, (double)g / i.Tamanho)); arq = i.Caminho.Substring(12); }
        var l = Linhas(mc).Where(x => !x.StartsWith("enableShaders=") && !(arq != null && x.StartsWith("shaderPack="))).ToList(); l.Add("enableShaders=" + (arq != null ? "true" : "false")); if (arq != null) l.Add("shaderPack=" + arq);
        Directory.CreateDirectory(Path.GetDirectoryName(Iris(mc))); File.WriteAllLines(Iris(mc), l);
    }
    // Arquivo solto na janela: descobre o que é olhando dentro e copia para a pasta certa.
    public static string Guardar(string mc, string arq) {
        string pasta = null;
        try { using (var z = ZipFile.OpenRead(arq)) { var n = z.Entries.Select(e => e.FullName.Replace('\\', '/')).ToList(); if (arq.EndsWith(".jar", StringComparison.OrdinalIgnoreCase)) pasta = n.Contains("fabric.mod.json") ? "mods" : null; else if (n.Any(x => x.StartsWith("shaders/") || x.Split('/').Length > 2 && x.Split('/')[1] == "shaders")) pasta = "shaderpacks"; else if (n.Contains("pack.mcmeta")) pasta = "resourcepacks"; } }
        catch (Exception) { }
        if (pasta == null) throw new Aviso(Path.GetFileName(arq) + " não é um mod de Fabric, um pacote de textura nem um shader.");
        var d = Path.Combine(mc, "eldravar", pasta); Directory.CreateDirectory(d); try { File.Copy(arq, Path.Combine(d, Path.GetFileName(arq)), true); } catch (IOException) { throw new Aviso("Não consegui copiar. Se o Minecraft estiver aberto, feche e tente de novo."); }
        return pasta == "mods" ? "Mod adicionado. Ele entra no próximo JOGAR." : pasta == "shaderpacks" ? "Shader adicionado. Escolha no jogo, em Vídeo." : "Textura adicionada. Ative no jogo, em Pacotes.";
    }
    static byte[] Servidores() {
        var m = new MemoryStream(); Action<byte[]> b = x => m.Write(x, 0, x.Length); Action<string> s = x => { var u = Encoding.UTF8.GetBytes(x); b(new[] { (byte)(u.Length >> 8), (byte)u.Length }); b(u); };
        b(new byte[] { 10, 0, 0, 9 }); s("servers"); b(new byte[] { 10, 0, 0, 0, 1, 8 }); s("name"); s("Eldravar"); b(new byte[] { 8 }); s("ip"); s(Endereco); b(new byte[] { 0, 0 }); return m.ToArray();
    }
    public static bool LauncherAberto() { return Process.GetProcessesByName("MinecraftLauncher").Length > 0; }
    // O launcher oficial regrava este arquivo ao fechar; por isso ele precisa estar fechado.
    public static void Perfil(string mc, bool tirar = false) {
        var js = new JavaScriptSerializer { MaxJsonLength = int.MaxValue }; bool algum = false;
        foreach (var n in new[] { "launcher_profiles_microsoft_store.json", "launcher_profiles.json" }) {
            var a = Path.Combine(mc, n); bool existe = File.Exists(a); if (!existe && (algum || n != "launcher_profiles.json")) continue;
            var d = existe ? js.DeserializeObject(File.ReadAllText(a)) as Dictionary<string, object> : new Dictionary<string, object> { { "version", 3 } };
            if (d == null) throw new Aviso("O arquivo de perfis do Minecraft está com defeito. Abra o launcher oficial uma vez e tente de novo.");
            object o; var ps = d.TryGetValue("profiles", out o) ? o as Dictionary<string, object> : null; if (ps == null) d["profiles"] = ps = new Dictionary<string, object>();
            var agora = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ss.fffZ"); var p = ps.TryGetValue("eldravar", out o) ? o as Dictionary<string, object> : null;
            if (p == null) ps["eldravar"] = p = new Dictionary<string, object> { { "created", agora }, { "icon", "Diamond_Sword" } };
            if (tirar) ps.Remove("eldravar");
            p["name"] = "Eldravar"; p["type"] = "custom"; p["gameDir"] = Path.Combine(mc, "eldravar"); p["lastVersionId"] = Versao; p["lastUsed"] = agora;
            File.WriteAllText(a + ".novo", js.Serialize(d)); if (existe) { File.Copy(a, a + ".antes-eldravar", true); File.Delete(a); } File.Move(a + ".novo", a); algum = true;
        }
    }
    public static bool AbrirOficial() {
        var x86 = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86);
        foreach (var c in new[] { Path.Combine(x86, "Minecraft Launcher", "MinecraftLauncher.exe"), @"C:\XboxGames\Minecraft Launcher\Content\Minecraft.exe" }) if (File.Exists(c)) { Process.Start(new ProcessStartInfo(c) { WorkingDirectory = Path.GetDirectoryName(c) }); return true; }
        if (Directory.Exists(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Packages", "Microsoft.4297127D64EC6_8wekyb3d8bbwe"))) { Process.Start("explorer.exe", @"shell:AppsFolder\Microsoft.4297127D64EC6_8wekyb3d8bbwe!Minecraft"); return true; }
        return false;
    }
    public static bool NoAr() {
        try { var e = Endereco.Split(':'); using (var c = new TcpClient()) { var r = c.BeginConnect(e[0], int.Parse(e[1]), null, null); return r.AsyncWaitHandle.WaitOne(4000) && c.Connected; } } catch (Exception) { return false; }
    }
}

// Instala só para a pessoa, sem pedir administrador, e aparece em "Aplicativos" do Windows.
static class Instalador {
    public const string Chave = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\Eldravar";
    public static readonly string Pasta = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", "Eldravar");
    static string Mesa { get { return Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory); } }
    static string Menu { get { return Environment.GetFolderPath(Environment.SpecialFolder.Programs); } }
    public static bool Instalado { get { return string.Equals(Path.GetDirectoryName(Application.ExecutablePath), Pasta, StringComparison.OrdinalIgnoreCase); } }
    static void Atalho(string lnk, string exe) { dynamic w = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell")); var a = w.CreateShortcut(lnk); a.TargetPath = exe; a.WorkingDirectory = Path.GetDirectoryName(exe); a.Description = "Entrar em Eldravar"; a.Save(); }
    public static string Instalar(string origem, bool atalhoMesa) { return Instalar(origem, Pasta, Menu, atalhoMesa ? Mesa : null, Chave); }
    public static string Instalar(string origem, string pasta, string menu, string mesa, string chave) {
        Directory.CreateDirectory(pasta); var exe = Path.Combine(pasta, "Eldravar.exe");
        for (int t = 1; ; t++) try { File.Copy(origem, exe, true); break; } catch (IOException) { if (t == 20) throw new Aviso("O launcher de Eldravar está aberto. Feche e tente de novo."); Thread.Sleep(500); }
        Atalho(Path.Combine(menu, "Eldravar.lnk"), exe); if (mesa != null) Atalho(Path.Combine(mesa, "Eldravar.lnk"), exe);
        using (var k = Registry.CurrentUser.CreateSubKey(chave)) {
            k.SetValue("DisplayName", "Eldravar - Reinos de Dragões"); k.SetValue("DisplayVersion", FileVersionInfo.GetVersionInfo(exe).FileVersion); k.SetValue("Publisher", "Eldravar"); k.SetValue("DisplayIcon", exe); k.SetValue("InstallLocation", pasta);
            k.SetValue("UninstallString", "\"" + exe + "\" --desinstalar"); k.SetValue("EstimatedSize", (int)(new FileInfo(exe).Length / 1024)); k.SetValue("NoModify", 1); k.SetValue("NoRepair", 1);
        }
        return exe;
    }
    public static void Tirar(string pasta, string menu, string mesa, string chave) {
        foreach (var l in new[] { menu, mesa }) File.Delete(Path.Combine(l, "Eldravar.lnk")); Registry.CurrentUser.DeleteSubKeyTree(chave, false);
        // O programa não consegue apagar a si mesmo aberto: o cmd espera e apaga só o Eldravar.exe e a pasta, se ficar vazia.
        Process.Start(new ProcessStartInfo("cmd.exe", "/c ping -n 3 127.0.0.1 >nul & del \"" + Path.Combine(pasta, "Eldravar.exe") + "\" & rmdir \"" + pasta + "\"") { CreateNoWindow = true, UseShellExecute = false, WorkingDirectory = Path.GetTempPath() });
    }
    public static void Desinstalar(string mc) {
        if (MessageBox.Show("Quer desinstalar o launcher de Eldravar?", "Eldravar", MessageBoxButtons.YesNo, MessageBoxIcon.Question) != DialogResult.Yes) return;
        var jogo = Path.Combine(mc, "eldravar");
        if (Directory.Exists(jogo) && MessageBox.Show("Apagar também os mods, as configurações e os prints de Eldravar?\nSeus outros mundos do Minecraft não mudam.", "Eldravar", MessageBoxButtons.YesNo, MessageBoxIcon.Question, MessageBoxDefaultButton.Button2) == DialogResult.Yes)
            try { if (Pacote.LauncherAberto()) throw new Aviso("Feche o launcher do Minecraft antes de apagar os mods."); Pacote.Perfil(mc, true); Directory.Delete(jogo, true); var v = Path.Combine(mc, "versions", Pacote.Versao); if (Directory.Exists(v)) Directory.Delete(v, true); }
            catch (Exception e) { MessageBox.Show(e.Message, "Eldravar", MessageBoxButtons.OK, MessageBoxIcon.Warning); return; }
        Tirar(Pasta, Menu, Mesa, Chave); MessageBox.Show("Eldravar foi desinstalado.", "Eldravar", MessageBoxButtons.OK, MessageBoxIcon.Information);
    }
}

class Janela : Form {
    // Tudo é desenhado em 450x260 e ampliado 2x sem suavizar; a arte de fundo tem 225x130.
    static readonly Color Ouro = Color.FromArgb(242, 197, 92), Creme = Color.FromArgb(255, 248, 226), Preto = Color.FromArgb(14, 11, 28);
    readonly Image fundo = Image.FromStream(new MemoryStream(Pacote.Recurso("fundo.png"))); readonly Bitmap tela = new Bitmap(450, 260);
    static readonly Rectangle botao = new Rectangle(302, 221, 136, 32), fechar = new Rectangle(431, 5, 14, 14), mini = new Rectangle(414, 5, 14, 14), barra = new Rectangle(12, 246, 276, 8);
    public void Exemplo() { servidor = "Servidor no ar"; luz = Color.FromArgb(96, 214, 110); parte = .62; }
    static readonly Rectangle abrir = new Rectangle(302, 202, 136, 17), painel = new Rectangle(75, 74, 300, 122);
    static readonly string[,] Opcoes = { { "Pasta de mods", "mods" }, { "Pasta de texturas", "resourcepacks" }, { "Pasta de shaders", "shaderpacks" }, { "Meus prints", "screenshots" } };
    // 0 e 1: shaders; 2 a 5: pastas; 6: fechar; 7 e 8: abas
    static Rectangle Opcao(int i) { return i < 2 ? new Rectangle(283, 103 + i * 36, 80, 22) : i < 6 ? new Rectangle(85 + (i - 2) % 2 * 142, 106 + (i - 2) / 2 * 27, 138, 22) : i == 6 ? new Rectangle(357, 78, 14, 14) : new Rectangle(i == 7 ? 81 : 164, 78, i == 7 ? 80 : 120, 15); }
    bool aberto, pastas; string shader = ""; bool[] tem = new bool[2]; int emcima = -1;
    int Qual(Point p) { for (int i = 0; aberto && i < 9; i++) if ((i > 5 || (i > 1) == pastas) && Opcao(i).Contains(p)) return i; return -1; }
    void Ver() { shader = Pacote.ShaderAtual(mc); tem = new[] { Pacote.TemShader(mc, 0), Pacote.TemShader(mc, 1) }; Invalidate(); }
    void Personalizar() { aberto = !aberto; Ver(); }
    void Escolher(int i) {
        if (i == 6) { Personalizar(); return; } if (i > 6) { pastas = i == 8; Ver(); return; }
        if (i > 1) { try { Process.Start("explorer.exe", "\"" + Pacote.Pasta(mc, Opcoes[i - 2, 1]) + "\""); } catch (Exception e) { MessageBox.Show(this, e.Message, "Eldravar", MessageBoxButtons.OK, MessageBoxIcon.Warning); } return; }
        if (ocupado) return; bool desliga = shader == Pacote.Shaders[i][0]; ocupado = true; Invalidate();
        ThreadPool.QueueUserWorkItem(_ => {
            string erro = null; try { Pacote.LigarShader(mc, desliga ? -1 : i, (t, p) => Na(() => { texto = t; parte = p; })); } catch (Exception e) { erro = e.Message; }
            Na(() => { ocupado = false; parte = 0; Ver(); texto = erro != null ? "Não deu para trocar o shader." : desliga ? "Shader desligado." : "Shader ligado. Vale quando o jogo abrir."; if (erro != null) MessageBox.Show(this, erro, "Eldravar", MessageBoxButtons.OK, MessageBoxIcon.Warning); });
        });
    }
    void Soltar(string[] arqs) { var erros = new List<string>(); foreach (var a in arqs) try { texto = Pacote.Guardar(mc, a); } catch (Exception e) { erros.Add(e.Message); } Invalidate(); if (erros.Count > 0) MessageBox.Show(this, string.Join("\n", erros), "Eldravar", MessageBoxButtons.OK, MessageBoxIcon.Warning); }
    public void MostrarPainel(bool p) { aberto = true; pastas = p; tem[0] = true; shader = "MakeUp"; }
    static Point Meio(Point p) { return new Point(p.X / 2, p.Y / 2); }
    readonly string mc; readonly bool instala; string texto = "É preciso ter o Minecraft Java original.", servidor = "Vendo o servidor..."; Color luz = Color.Gray; double parte; bool sobre, ocupado;
    public Janela(string pasta, bool instalar) {
        mc = pasta; instala = instalar; if (instala) texto = "Instala só para você. Leva um segundo."; Text = "Eldravar"; AccessibleName = "Launcher de Eldravar"; FormBorderStyle = FormBorderStyle.None; ClientSize = new Size(900, 520); StartPosition = FormStartPosition.CenterScreen; DoubleBuffered = true; KeyPreview = true; AutoScaleMode = AutoScaleMode.None;
        try { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); } catch (Exception) { }
        Shown += (s, e) => ThreadPool.QueueUserWorkItem(_ => { bool ok = Pacote.NoAr(); Na(() => { servidor = ok ? "Servidor no ar" : "Servidor fora do ar"; luz = ok ? Color.FromArgb(96, 214, 110) : Color.FromArgb(230, 80, 80); }); });
        if (!instala) Shown += (s, e) => { // versão nova: baixa, abre o instalador novo e sai
            ocupado = true; texto = "Procurando atualizações..."; ThreadPool.QueueUserWorkItem(_ => { var n = Pacote.BaixarNovo((t, p) => Na(() => { texto = t; parte = p; })); Na(() => { ocupado = false; if (n != null) { Process.Start(n, "--atualizar"); Close(); return; } parte = 0; texto = "Tudo em dia. É preciso ter o Minecraft Java original."; }); });
        };
        if (!instala) { AllowDrop = true; DragEnter += (s, e) => { if (e.Data.GetDataPresent(DataFormats.FileDrop)) e.Effect = DragDropEffects.Copy; }; DragDrop += (s, e) => { var f = (string[])e.Data.GetData(DataFormats.FileDrop); BeginInvoke((Action)(() => Soltar(f))); }; }
        FormClosing += (s, e) => { if (ocupado && MessageBox.Show(this, "Ainda estou preparando o jogo. Quer sair mesmo assim?", "Eldravar", MessageBoxButtons.YesNo, MessageBoxIcon.Question) == DialogResult.No) e.Cancel = true; };
    }
    void Na(Action a) { try { BeginInvoke((Action)(() => { a(); Invalidate(); })); } catch (InvalidOperationException) { } }
    protected override void OnKeyDown(KeyEventArgs e) { if (e.KeyCode == Keys.Enter) Jogar(); else if (e.KeyCode == Keys.Escape) { if (aberto) Personalizar(); else Close(); } }
    protected override void OnMouseMove(MouseEventArgs e) {
        var p = Meio(e.Location); int q = Qual(p); bool s = !(aberto && painel.Contains(p)) && botao.Contains(p), o = !instala && abrir.Contains(p);
        Cursor = s || o || q >= 0 || fechar.Contains(p) || mini.Contains(p) ? Cursors.Hand : Cursors.Default; int novo = o ? 9 : q; if (s != sobre || novo != emcima) { sobre = s; emcima = novo; Invalidate(); }
    }
    protected override void OnMouseUp(MouseEventArgs e) { if (e.Button != MouseButtons.Left) return; int q = Qual(Meio(e.Location)); if (q >= 0) { Escolher(q); return; } if (aberto && painel.Contains(Meio(e.Location))) return; if (!instala && abrir.Contains(Meio(e.Location))) { Personalizar(); return; } if (botao.Contains(Meio(e.Location))) Jogar(); else if (fechar.Contains(Meio(e.Location))) Close(); else if (mini.Contains(Meio(e.Location))) WindowState = FormWindowState.Minimized; }
    protected override void WndProc(ref Message m) { // arrastar pela parte de cima
        base.WndProc(ref m); if (m.Msg == 0x84) { long l = m.LParam.ToInt64(); var p = PointToClient(new Point((short)(l & 0xffff), (short)((l >> 16) & 0xffff))); if (p.Y < 60 && p.X < 815) m.Result = (IntPtr)2; }
    }
    void Jogar() {
        if (ocupado) return;
        if (instala) {
            try { var x = Instalador.Instalar(Application.ExecutablePath, true); Process.Start(x); Close(); }
            catch (Exception e) { MessageBox.Show(this, e is Aviso ? e.Message : "Não consegui instalar: " + e.Message, "Eldravar", MessageBoxButtons.OK, MessageBoxIcon.Warning); }
            return;
        }
        ocupado = true; parte = 0; Invalidate();
        ThreadPool.QueueUserWorkItem(_ => {
            string fim = "Boa aventura! No Minecraft, clique em JOGAR.", erro = null; var ult = DateTime.MinValue;
            try {
                while (Pacote.LauncherAberto()) { bool ok = false; Invoke((Action)(() => ok = MessageBox.Show(this, "Feche o launcher do Minecraft para eu preparar o perfil de Eldravar. Depois clique em Repetir.", "Eldravar", MessageBoxButtons.RetryCancel, MessageBoxIcon.Information) == DialogResult.Retry)); if (!ok) throw new Aviso("Feche o launcher do Minecraft e clique em JOGAR."); }
                Pacote.Instalar(mc, (t, p) => { if ((DateTime.Now - ult).TotalMilliseconds < 60 && p < 1) return; ult = DateTime.Now; Na(() => { texto = t; parte = p; }); });
                Pacote.Perfil(mc);
                if (!Pacote.AbrirOficial()) { Process.Start("https://www.minecraft.net/pt-br/download"); fim = "Tudo instalado. Falta o launcher oficial: abri a página para você baixar."; }
            } catch (Exception e) { erro = e is Aviso ? e.Message : "Algo deu errado: " + e.Message; }
            Na(() => { ocupado = false; parte = erro == null ? 1 : 0; texto = erro == null ? fim : "Não terminou. Clique em JOGAR para tentar de novo."; if (erro != null) MessageBox.Show(this, erro, "Eldravar", MessageBoxButtons.OK, MessageBoxIcon.Warning); });
        });
    }
    static void Caixa(Graphics g, Rectangle r, Color c) { using (var b = new SolidBrush(c)) g.FillRectangle(b, r); }
    static void Botao(Graphics g, Rectangle r, Color meio, Color luz, Color sombra, Color borda) {
        Caixa(g, r, Preto); r.Inflate(-1, -1); Caixa(g, r, borda); r.Inflate(-1, -1); Caixa(g, r, meio);
        var q = new Random(9); for (int i = 0; i < r.Width * r.Height / 26; i++) Caixa(g, new Rectangle(r.X + q.Next(r.Width - 4), r.Y + q.Next(r.Height), q.Next(2, 5), 1), Color.FromArgb(q.Next(14, 40), q.Next(2) == 0 ? Color.White : Color.Black));
        Caixa(g, new Rectangle(r.X, r.Y, r.Width, 1), luz); Caixa(g, new Rectangle(r.X, r.Y, 1, r.Height), luz); Caixa(g, new Rectangle(r.X, r.Bottom - 2, r.Width, 2), sombra);
    }
    static void Letras(Graphics g, string t, Font f, Color c, int x, int y) { using (var s = new SolidBrush(Preto)) using (var b = new SolidBrush(c)) { g.DrawString(t, f, s, x + 1, y + 1, StringFormat.GenericTypographic); g.DrawString(t, f, b, x, y, StringFormat.GenericTypographic); } }
    static void Pedra(Graphics g, Rectangle r, string t, Font f, bool viva) { Botao(g, r, viva ? Color.FromArgb(116, 120, 142) : Color.FromArgb(86, 88, 106), Color.FromArgb(156, 160, 180), Color.FromArgb(54, 56, 70), viva ? Color.White : Color.FromArgb(70, 72, 88)); NoMeio(g, t, f, viva ? Color.White : Creme, r); }
    static void NoMeio(Graphics g, string t, Font f, Color c, Rectangle r) { var m = g.MeasureString(t, f, 999, StringFormat.GenericTypographic); Letras(g, t, f, c, r.X + (int)(r.Width - m.Width) / 2, r.Y + (int)(r.Height - m.Height) / 2); }
    protected override void OnPaint(PaintEventArgs e) {
        using (var g = Graphics.FromImage(tela)) using (var nor = new Font("Tahoma", 11, FontStyle.Regular, GraphicsUnit.Pixel)) using (var neg = new Font("Tahoma", 11, FontStyle.Bold, GraphicsUnit.Pixel)) using (var bot = new Font("Tahoma", 19, FontStyle.Bold, GraphicsUnit.Pixel)) {
            g.TextRenderingHint = TextRenderingHint.SingleBitPerPixelGridFit; g.InterpolationMode = InterpolationMode.NearestNeighbor; g.PixelOffsetMode = PixelOffsetMode.Half; g.DrawImage(fundo, new Rectangle(0, 0, 450, 260), 0, 0, 225, 130, GraphicsUnit.Pixel); g.PixelOffsetMode = PixelOffsetMode.None;
            Letras(g, "Reinos de Dragões", neg, Creme, 18, 62);
            Caixa(g, new Rectangle(12, 221, 7, 7), Preto); Caixa(g, new Rectangle(13, 222, 5, 5), luz); Letras(g, servidor, nor, Creme, 23, 218); Letras(g, texto, nor, Color.FromArgb(214, 208, 232), 12, 231);
            Caixa(g, barra, Preto); Caixa(g, new Rectangle(barra.X + 1, barra.Y + 1, barra.Width - 2, barra.Height - 2), Color.FromArgb(44, 40, 62)); int w = (int)((barra.Width - 2) * parte);
            Caixa(g, new Rectangle(barra.X + 1, barra.Y + 1, w, 6), Color.FromArgb(94, 190, 58)); Caixa(g, new Rectangle(barra.X + 1, barra.Y + 1, w, 2), Color.FromArgb(182, 244, 120)); Caixa(g, new Rectangle(barra.X + 1, barra.Bottom - 2, w, 1), Color.FromArgb(48, 112, 36));
            for (int i = 1; i < 12; i++) Caixa(g, new Rectangle(barra.X + i * 23, barra.Y + 1, 1, 6), Color.FromArgb(120, Preto));
            bool viva = sobre && !ocupado; if (ocupado) Botao(g, botao, Color.FromArgb(70, 70, 84), Color.FromArgb(104, 104, 120), Color.FromArgb(46, 46, 58), Color.FromArgb(90, 90, 104)); else Botao(g, botao, viva ? Color.FromArgb(104, 178, 66) : Color.FromArgb(82, 150, 54), viva ? Color.FromArgb(196, 246, 140) : Color.FromArgb(150, 214, 98), Color.FromArgb(44, 92, 34), viva ? Color.White : Ouro);
            NoMeio(g, ocupado ? "PREPARANDO" : instala ? "INSTALAR" : "JOGAR", ocupado ? neg : bot, ocupado ? Color.Silver : Color.White, botao);
            if (!instala) Pedra(g, abrir, "PERSONALIZAR", neg, emcima == 9);
            if (aberto) {
                Caixa(g, painel, Preto); var q = painel; q.Inflate(-1, -1); Caixa(g, q, Ouro); q.Inflate(-1, -1); Caixa(g, q, Color.FromArgb(38, 33, 58)); var claro = Color.FromArgb(214, 208, 232);
                for (int i = 7; i < 9; i++) { bool esta = pastas == (i == 8); if (esta) Caixa(g, new Rectangle(Opcao(i).X, Opcao(i).Bottom, Opcao(i).Width, 2), Ouro); NoMeio(g, i == 7 ? "Shaders" : "Mods e pastas", neg, esta || emcima == i ? Color.White : Color.FromArgb(160, 154, 186), Opcao(i)); }
                Pedra(g, Opcao(6), "x", neg, emcima == 6);
                if (pastas) for (int i = 2; i < 6; i++) Pedra(g, Opcao(i), Opcoes[i - 2, 0], nor, emcima == i);
                else for (int i = 0; i < 2; i++) {
                    int y = 99 + i * 36; Caixa(g, new Rectangle(81, y, 288, 32), Color.FromArgb(56, 49, 82)); Letras(g, Pacote.Shaders[i][0], neg, Color.White, 87, y + 2); if (i == 0) Letras(g, "RECOMENDADO", neg, Ouro, 142, y + 2); Letras(g, Pacote.Shaders[i][2], nor, claro, 87, y + 16);
                    bool on = shader == Pacote.Shaders[i][0]; if (on) { Botao(g, Opcao(i), Color.FromArgb(82, 150, 54), Color.FromArgb(150, 214, 98), Color.FromArgb(44, 92, 34), emcima == i ? Color.White : Color.FromArgb(48, 92, 40)); NoMeio(g, emcima == i ? "DESLIGAR" : "LIGADO", neg, Color.White, Opcao(i)); } else Pedra(g, Opcao(i), tem[i] ? "LIGAR" : "INSTALAR", neg, emcima == i);
                }
                NoMeio(g, pastas ? "Ou arraste um mod ou textura para cá" : "Tem outro shader? Arraste o .zip para cá", nor, claro, new Rectangle(85, 173, 280, 18));
            }
            Botao(g, mini, Color.FromArgb(92, 94, 110), Color.FromArgb(150, 152, 168), Color.FromArgb(56, 58, 72), Color.FromArgb(70, 72, 88)); Caixa(g, new Rectangle(mini.X + 4, mini.Y + 8, 6, 2), Color.White);
            Botao(g, fechar, Color.FromArgb(176, 40, 52), Color.FromArgb(236, 110, 118), Color.FromArgb(112, 20, 34), Color.FromArgb(130, 26, 40)); for (int i = 0; i < 6; i++) { Caixa(g, new Rectangle(fechar.X + 4 + i, fechar.Y + 4 + i, 1, 1), Color.White); Caixa(g, new Rectangle(fechar.X + 9 - i, fechar.Y + 4 + i, 1, 1), Color.White); }
        }
        e.Graphics.InterpolationMode = InterpolationMode.NearestNeighbor; e.Graphics.PixelOffsetMode = PixelOffsetMode.Half; e.Graphics.DrawImage(tela, new Rectangle(0, 0, 900, 520), 0, 0, 450, 260, GraphicsUnit.Pixel);
    }
}

static class Programa {
    [System.Runtime.InteropServices.DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    [STAThread] static int Main(string[] a) {
        ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12;
        var mc = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), ".minecraft");
        if (a.Length == 2 && a[0] == "--instalar") { // teste sem janela, em outra pasta
            Directory.CreateDirectory(a[1]); var log = Path.Combine(a[1], "teste.log");
            try { foreach (var ruim in new[] { "mods/../x.jar|" + new string('a', 128) + "|1|interno", "mods/x.jar|" + new string('a', 128) + "|1|http://cdn.modrinth.com/x", "mods/x.jar|" + new string('a', 128) + "|1|https://evil.com/x", "x.exe|" + new string('a', 128) + "|1|interno" }) { bool passou = true; try { Pacote.Ler(ruim); } catch (InvalidDataException) { passou = false; } if (passou) throw new Exception("lista perigosa aceita: " + ruim); }
                Pacote.Instalar(a[1], (t, p) => { }); Pacote.Perfil(a[1]);
                var ini = Path.Combine(Pacote.Pasta(a[1], "config"), "iris.properties"); File.WriteAllText(ini, "maxShadowRenderDistance=8\nenableShaders=false\nshaderPack=\n"); if (Pacote.TemShader(a[1], 0) || Pacote.ShaderAtual(a[1]) != "") throw new Exception("shader entrou sem pedir");
                Pacote.LigarShader(a[1], 0, (t, p) => { }); if (!Pacote.TemShader(a[1], 0) || Pacote.ShaderAtual(a[1]) != "MakeUp" || !File.ReadAllText(ini).Contains("maxShadowRenderDistance=8")) throw new Exception("shader não ligou");
                Pacote.LigarShader(a[1], -1, null); if (Pacote.ShaderAtual(a[1]) != "") throw new Exception("shader não desligou");
                bool lixo = true; try { Pacote.Guardar(a[1], log + ".zip"); } catch (Aviso) { lixo = false; } if (lixo) throw new Exception("arquivo ruim aceito");
                foreach (var z in Directory.GetFiles(Pacote.Pasta(a[1], "shaderpacks"))) { var c = Path.Combine(a[1], "Meu.zip"); File.Copy(z, c, true); Pacote.Guardar(a[1], c); if (!File.Exists(Path.Combine(Pacote.Pasta(a[1], "shaderpacks"), "Meu.zip"))) throw new Exception("arraste não copiou"); }
                File.WriteAllText(log, "OK"); return 0; } catch (Exception e) { File.WriteAllText(log, e.ToString()); return 1; }
        }
        SetProcessDPIAware(); Application.EnableVisualStyles();
        if (a.Length == 3 && a[0] == "--foto") { using (var j = new Janela(mc, a[2] == "instalar")) using (var b = new Bitmap(900, 520)) { j.CreateControl(); j.Exemplo(); if (a[2] == "shaders" || a[2] == "pastas") j.MostrarPainel(a[2] == "pastas"); j.DrawToBitmap(b, new Rectangle(0, 0, 900, 520)); b.Save(a[1]); } return 0; }
        if (a.Contains("--desinstalar")) { Instalador.Desinstalar(mc); return 0; }
        if (a.Contains("--atualizar")) { try { Process.Start(Instalador.Instalar(Application.ExecutablePath, false)); return 0; } catch (Exception e) { MessageBox.Show("Não consegui atualizar: " + e.Message, "Eldravar"); return 1; } }
        bool novo; using (new Mutex(true, Instalador.Instalado ? "EldravarLauncher" : "EldravarInstalador", out novo)) { if (novo) Application.Run(new Janela(mc, !Instalador.Instalado)); } return 0;
    }
}
