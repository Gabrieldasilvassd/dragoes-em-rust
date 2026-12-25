// Launcher de Eldravar: baixa os mods, prepara o perfil e abre o launcher oficial do Minecraft (é nele que a pessoa entra na conta).
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Text;
using System.Drawing.Imaging;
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
[assembly: AssemblyVersion("1.4.0.0")]

class Item { public string Caminho, Sha, Url; public long Tamanho; }
class Aviso : Exception { public Aviso(string m) : base(m) { } }

static class Pacote {
    const string Raiz = "https://raw.githubusercontent.com/Gabrieldasilvassd/dragoes-em-rust/main/launcher/", Lista = Raiz + "pacote.txt";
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
    static string Remota(string u = Lista) { using (var r = Pedido(u).GetResponse()) using (var s = new StreamReader(r.GetResponseStream(), Encoding.UTF8)) return s.ReadToEnd(); }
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
    // Aba Atualizações. Linhas "~|feitas/total|título|texto" (em andamento), "-||título|texto" (a seguir) e "+|data|título|texto" (pronto).
    public static List<string[]> LerNovidades(string t) {
        var r = t.Split('\n').Select(l => l.Trim().Split('|')).Where(c => c.Length == 4 && (c[0] == "~" || c[0] == "-" || c[0] == "+") && c[2] != "").Take(60).ToList();
        if (r.Count == 0) throw new InvalidDataException("sem novidades"); return r;
    }
    public static double Andamento(string c) { var p = c.Split('/'); double a, b; return p.Length == 2 && double.TryParse(p[0], out a) && double.TryParse(p[1], out b) && b > 0 ? Math.Max(0, Math.Min(1, a / b)) : 0; }
    public static List<string[]> Novidades(bool rede) { if (rede) try { return LerNovidades(Remota(Raiz + "novidades.txt")); } catch (Exception) { } return LerNovidades(Texto("novidades.txt")); }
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
        var antes = File.Exists(reg) ? File.ReadAllLines(reg) : new string[0];
        foreach (var v in antes.Except(novos).Where(v => !v.Contains("..") && (v.StartsWith("mods/") || v.StartsWith("resourcepacks/") || v.StartsWith("shaderpacks/")))) { var p = Path.Combine(jogo, v.Replace('/', '\\')); if (File.Exists(p)) File.Delete(p); }
        File.WriteAllLines(reg, novos);
        diz("Preparando o jogo...", 1);
        var pv = Path.Combine(mc, "versions", Versao); Directory.CreateDirectory(pv);
        File.WriteAllText(Path.Combine(pv, Versao + ".json"), Endereco == "" ? Texto("versao.json").Replace("\"--quickPlayMultiplayer\", \"@ENDERECO@\"", "") : Texto("versao.json").Replace("@ENDERECO@", Endereco));
        var op = Path.Combine(jogo, "options.txt");
        if (!File.Exists(op)) File.WriteAllText(op, "lang:pt_br\nresourcePacks:[\"vanilla\"" + string.Concat(itens.Where(i => i.Caminho.StartsWith("resourcepacks/")).Select(i => ",\"file/" + i.Caminho.Substring(14) + "\"")) + "]\n");
        else LigarNovos(op, novos.Except(antes));
        ArrumarServidor(jogo);
    }
    // Liga só os pacotes que acabaram de entrar na lista; o que a pessoa desligou antes continua desligado.
    static void LigarNovos(string op, IEnumerable<string> novos) {
        var l = File.ReadAllLines(op); int n = Array.FindIndex(l, x => x.StartsWith("resourcePacks:[") && x.EndsWith("]")); if (n < 0) return;
        foreach (var v in novos.Where(x => x.StartsWith("resourcepacks/"))) { var nome = "\"file/" + v.Substring(14) + "\""; if (!l[n].Contains(nome)) l[n] = l[n].Substring(0, l[n].Length - 1) + (l[n].EndsWith("[]") ? "" : ",") + nome + "]"; }
        File.WriteAllLines(op, l);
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
    // Mantém "Eldravar" da lista do Multijogador no endereço atual: é por ela que se volta depois de desconectar. Os outros servidores não mudam.
    public static void ArrumarServidor(string jogo) {
        if (Endereco == "") return;
        var sv = Path.Combine(jogo, "servers.dat"); if (!File.Exists(sv)) { File.WriteAllBytes(sv, Servidores()); return; }
        var d = File.ReadAllBytes(sv); var novo = TrocarEndereco(d, Endereco); if (novo == null) return;
        File.WriteAllBytes(sv + ".novo", novo); File.Copy(sv, sv + ".antes-eldravar", true); File.Delete(sv); File.Move(sv + ".novo", sv);
    }
    // Devolve null quando já está certo ou quando o arquivo tem algo que não conhecemos: aí é melhor não mexer.
    public static byte[] TrocarEndereco(byte[] d, string certo) {
        var ini = new byte[] { 10, 0, 0, 9, 0, 7, 115, 101, 114, 118, 101, 114, 115, 10 }; if (d.Length < 19 || !d.Take(14).SequenceEqual(ini)) return null;
        try {
            int p = 14; Func<int> curto = () => { p += 2; return d[p - 2] << 8 | d[p - 1]; }; Func<string> texto = () => { int n = curto(); p += n; return Encoding.UTF8.GetString(d, p - n, n); };
            int quantos = d[p] << 24 | d[p + 1] << 16 | d[p + 2] << 8 | d[p + 3]; p += 4;
            for (int i = 0; i < quantos; i++) {
                string nome = "", ip = null; int onde = 0, tam = 0;
                for (int tipo; (tipo = d[p++]) != 0;) {
                    var chave = texto(); if (tipo == 1) { p++; continue; } if (tipo != 8) return null;
                    int antes = p; var v = texto(); if (chave == "name") nome = v; if (chave == "ip") { ip = v; onde = antes; tam = p - antes; }
                }
                if (nome != "Eldravar" || ip == null) continue;
                if (ip == certo) return null;
                var u = Encoding.UTF8.GetBytes(certo); return d.Take(onde).Concat(new[] { (byte)(u.Length >> 8), (byte)u.Length }).Concat(u).Concat(d.Skip(onde + tam)).ToArray();
            }
        } catch (IndexOutOfRangeException) { } catch (ArgumentException) { }
        return null;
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
    // Desenhada em 1000x580 e ampliada conforme a escala do Windows.
    static readonly Color Branco = Color.FromArgb(244, 243, 240), Cinza = Color.FromArgb(178, 180, 190), Verde = Color.FromArgb(104, 200, 120), Vermelho = Color.FromArgb(232, 96, 92), Claro = Color.FromArgb(236, 233, 226), Tinta = Color.FromArgb(20, 21, 27);
    static Image Img(string n) { return Image.FromStream(new MemoryStream(Pacote.Recurso(n))); }
    static Font F(string n, float t, FontStyle s = FontStyle.Regular) { return new Font(n, t, s, GraphicsUnit.Pixel); }
    readonly Image fundo = Img("fundo.jpg"); readonly Image[] fotos = { Img("card-reino.jpg"), Img("card-arena.jpg"), Img("card-porto.jpg") }; readonly TextureBrush vidro;
    readonly Font grande = F("Segoe UI Semibold", 25), titulo = F("Segoe UI Semibold", 17), forte = F("Segoe UI Semibold", 14), normal = F("Segoe UI", 13), miudo = F("Segoe UI", 12), icone = F("Segoe MDL2 Assets", 17), pequeno = F("Segoe MDL2 Assets", 11);
    static readonly string[,] Pastas = { { "Mods", "mods", "Coisas a mais no seu jogo" }, { "Texturas", "resourcepacks", "Muda a aparência dos blocos" }, { "Shaders", "shaderpacks", "Luz, sombra e água" }, { "Meus prints", "screenshots", "As fotos que você tirou no jogo" } };
    static readonly string[,] Cards = { { "O reino", "Castelo, vila, porto e\ntorre para explorar." }, { "A arena", "Desafios para lutar\nsozinho ou em grupo." }, { "Shader leve", "Luz e água bonitas.\nClique para instalar." } };
    static readonly string[] Dicas = { "Início", "Shaders", "Mods e pastas", "Atualizações" };
    const int Jogo = 10, Fechar = 11, Mini = 12, Sh = 20, Pa = 30, Card = 42;
    static readonly int[] Todos = { 0, 1, 2, 3, Jogo, Fechar, Mini, Sh, Sh + 1, Pa, Pa + 1, Pa + 2, Pa + 3, Card };
    static readonly Rectangle caixa = new Rectangle(738, 386, 238, 170), painel = new Rectangle(92, 64, 620, 492), novidades = new Rectangle(92, 346, 620, 210);
    readonly string mc; readonly bool instala; readonly float k; int pagina, sobre = -1; bool ocupado; double parte; string texto = "É preciso ter o Minecraft Java original.", servidor = "Vendo o servidor...", shader = ""; Color luz = Color.Gray; bool[] tem = new bool[2]; List<string[]> novas = Pacote.Novidades(false); int rolar;

    static Rectangle R(int i) {
        if (i < 4) return new Rectangle(24, 72 + i * 48, 40, 40);
        if (i == Jogo) return new Rectangle(750, 500, 214, 44); if (i == Fechar) return new Rectangle(954, 8, 36, 28); if (i == Mini) return new Rectangle(914, 8, 36, 28);
        if (i < Pa) return new Rectangle(576, 146 + (i - Sh) * 92, 112, 36); if (i < Pa + 4) return new Rectangle(576, 146 + (i - Pa) * 74, 112, 34);
        return new Rectangle(novidades.X + 16 + (i - 40) * 199, novidades.Y + 44, 190, 150);
    }
    bool Ativo(int i) { return i == Jogo || i == Fechar || i == Mini || !instala && (i < 4 || i >= Sh && i < Pa && pagina == 1 || i >= Pa && i < Card && pagina == 2 || i == Card && pagina == 0); }
    int Qual(Point p) { p = new Point((int)(p.X / k), (int)(p.Y / k)); foreach (var i in Todos) if (Ativo(i) && R(i).Contains(p)) return i; return -1; }

    public Janela(string pasta, bool instalar) {
        mc = pasta; instala = instalar; if (instala) texto = "Instala só para você. Leva um segundo."; Text = "Eldravar"; AccessibleName = "Launcher de Eldravar"; FormBorderStyle = FormBorderStyle.None; AutoScaleMode = AutoScaleMode.None; StartPosition = FormStartPosition.CenterScreen; DoubleBuffered = true; KeyPreview = true;
        using (var g = Graphics.FromHwnd(IntPtr.Zero)) k = g.DpiX / 96f; var tela = Screen.PrimaryScreen.WorkingArea; k = Math.Min(k, Math.Min(tela.Width / 1000f, tela.Height / 580f)); ClientSize = new Size((int)(1000 * k), (int)(580 * k));
        using (var c = Forma(new RectangleF(0, 0, ClientSize.Width, ClientSize.Height), 14 * k)) Region = new Region(c);
        var menor = new Bitmap(50, 29); using (var g = Graphics.FromImage(menor)) { g.InterpolationMode = InterpolationMode.HighQualityBicubic; g.DrawImage(fundo, 0, 0, 50, 29); } // fundo borrado, para os painéis de vidro
        var borrado = new Bitmap(1000, 580); using (var g = Graphics.FromImage(borrado)) using (var a = new ImageAttributes()) { a.SetWrapMode(WrapMode.TileFlipXY); g.InterpolationMode = InterpolationMode.HighQualityBicubic; g.PixelOffsetMode = PixelOffsetMode.Half; g.DrawImage(menor, new Rectangle(0, 0, 1000, 580), 0, 0, 50, 29, GraphicsUnit.Pixel, a); } vidro = new TextureBrush(borrado);
        try { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath); } catch (Exception) { } if (!instala) Ver();
        Shown += (s, e) => ThreadPool.QueueUserWorkItem(_ => { bool ok = Pacote.NoAr(); Na(() => { servidor = ok ? "Servidor no ar" : Pacote.Endereco == "" ? "O servidor abre em breve" : "Servidor fora do ar"; luz = ok ? Verde : Pacote.Endereco == "" ? Color.Goldenrod : Vermelho; }); });
        if (!instala) Shown += (s, e) => ThreadPool.QueueUserWorkItem(_ => { var n = Pacote.Novidades(true); Na(() => novas = n); });
        if (!instala) Shown += (s, e) => { // versão nova: baixa, abre o instalador novo e sai
            ocupado = true; texto = "Procurando atualizações..."; ThreadPool.QueueUserWorkItem(_ => { var n = Pacote.BaixarNovo((t, p) => Na(() => { texto = t; parte = p; })); Na(() => { ocupado = false; if (n != null) { Process.Start(n, "--atualizar"); Close(); return; } parte = 0; texto = "Tudo em dia."; }); });
        };
        if (!instala) { AllowDrop = true; DragEnter += (s, e) => { if (e.Data.GetDataPresent(DataFormats.FileDrop)) e.Effect = DragDropEffects.Copy; }; DragDrop += (s, e) => { var f = (string[])e.Data.GetData(DataFormats.FileDrop); BeginInvoke((Action)(() => Soltar(f))); }; }
        FormClosing += (s, e) => { if (ocupado && MessageBox.Show(this, "Ainda estou preparando o jogo. Quer sair mesmo assim?", "Eldravar", MessageBoxButtons.YesNo, MessageBoxIcon.Question) == DialogResult.No) e.Cancel = true; };
    }
    public void Exemplo(int p) { servidor = "Servidor no ar"; luz = Verde; pagina = p; if (!instala) texto = "Tudo em dia."; tem = new[] { true, false }; shader = "MakeUp"; }
    void Na(Action a) { try { BeginInvoke((Action)(() => { a(); Invalidate(); })); } catch (InvalidOperationException) { } }
    void Erro(string t) { MessageBox.Show(this, t, "Eldravar", MessageBoxButtons.OK, MessageBoxIcon.Warning); }
    void Ver() { shader = Pacote.ShaderAtual(mc); tem = new[] { Pacote.TemShader(mc, 0), Pacote.TemShader(mc, 1) }; Invalidate(); }
    void Clicar(int i) {
        if (i == Jogo) Jogar(); else if (i == Fechar) Close(); else if (i == Mini) WindowState = FormWindowState.Minimized;
        else if (i >= 0 && i < 4) { pagina = i; Ver(); } else if (i == Card) { pagina = 1; Ver(); }
        else if (i >= Pa) { try { Process.Start("explorer.exe", "\"" + Pacote.Pasta(mc, Pastas[i - Pa, 1]) + "\""); } catch (Exception e) { Erro(e.Message); } }
        else if (i >= Sh) Shader(i - Sh);
    }
    void Shader(int n) {
        if (ocupado) return; bool desliga = shader == Pacote.Shaders[n][0]; ocupado = true; Invalidate();
        ThreadPool.QueueUserWorkItem(_ => {
            string erro = null; try { Pacote.LigarShader(mc, desliga ? -1 : n, (t, p) => Na(() => { texto = t; parte = p; })); } catch (Exception e) { erro = e.Message; }
            Na(() => { ocupado = false; parte = 0; Ver(); texto = erro != null ? "Não deu para trocar o shader." : desliga ? "Shader desligado." : "Shader ligado. Vale quando o jogo abrir."; if (erro != null) Erro(erro); });
        });
    }
    void Soltar(string[] arqs) { var erros = new List<string>(); foreach (var a in arqs) try { texto = Pacote.Guardar(mc, a); } catch (Exception e) { erros.Add(e.Message); } Ver(); if (erros.Count > 0) Erro(string.Join("\n", erros)); }
    protected override void OnKeyDown(KeyEventArgs e) { if (e.KeyCode == Keys.Enter) Jogar(); else if (e.KeyCode == Keys.Escape) { if (pagina > 0) Clicar(0); else Close(); } else if (!instala && e.KeyCode == Keys.Tab) Clicar((pagina + 1) % 4); }
    protected override bool ProcessDialogKey(Keys t) { if (t == Keys.Tab) { OnKeyDown(new KeyEventArgs(t)); return true; } return base.ProcessDialogKey(t); }
    protected override void OnMouseMove(MouseEventArgs e) { int q = Qual(e.Location); Cursor = q >= 0 ? Cursors.Hand : Cursors.Default; if (q != sobre) { sobre = q; Invalidate(); } }
    protected override void OnMouseLeave(EventArgs e) { sobre = -1; Invalidate(); }
    protected override void OnMouseUp(MouseEventArgs e) { if (e.Button == MouseButtons.Left) Clicar(Qual(e.Location)); }
    protected override void OnMouseWheel(MouseEventArgs e) { if (pagina == 3) { rolar = Math.Max(0, Math.Min(novas.Count - 1, rolar - Math.Sign(e.Delta))); Invalidate(); } }
    // Uma linha por novidade; a roda do mouse anda na lista.
    void Atualizacoes(Graphics g) {
        Vidro(g, painel); T(g, Dicas[3], grande, Branco, painel.X + 24, painel.Y + 18); int y = painel.Y + 62, x = painel.X + 24, i = rolar; string grupo = null;
        using (var s = new StringFormat(StringFormat.GenericTypographic) { Trimming = StringTrimming.EllipsisCharacter, FormatFlags = StringFormatFlags.NoWrap }) using (var cinza = new SolidBrush(Cinza)) for (; i < novas.Count; i++) {
            var n = novas[i]; bool faz = n[0] == "~"; int alto = faz ? 66 : 48; if (y + alto + (n[0] != grupo ? 24 : 0) > painel.Bottom - 34) break;
            if (n[0] != grupo) { grupo = n[0]; T(g, faz ? "Fazendo agora" : grupo == "-" ? "A seguir" : "Pronto", forte, Color.FromArgb(246, 212, 146), x, y + 2); y += 24; }
            Cheio(g, new Rectangle(painel.X + 14, y, painel.Width - 28, alto - 6), 10, Color.FromArgb(20, 255, 255, 255)); T(g, n[2], forte, Branco, x + 4, y + 4); g.DrawString(n[3], miudo, cinza, new RectangleF(x + 4, y + 23, painel.Width - 60, 17), s);
            var q = new Rectangle(painel.Right - 164, y + 5, 134, 16); using (var d = new StringFormat(StringFormat.GenericTypographic) { Alignment = StringAlignment.Far }) g.DrawString(faz ? n[1].Replace("/", " de ") + " etapas" : n[1], miudo, cinza, q, d);
            if (faz) { var b = new RectangleF(x + 4, y + 47, painel.Width - 56, 5); Cheio(g, b, 2.5f, Color.FromArgb(40, 255, 255, 255)); float w = (float)(b.Width * Pacote.Andamento(n[1])); if (w > 5) Cheio(g, new RectangleF(b.X, b.Y, w, 5), 2.5f, Claro); }
            y += alto;
        }
        if (i < novas.Count || rolar > 0) T(g, "Use a roda do mouse para ver mais.", miudo, Cinza, x, painel.Bottom - 26);
    }
    protected override void WndProc(ref Message m) { // arrastar pela parte de cima
        base.WndProc(ref m); if (m.Msg == 0x84) { long l = m.LParam.ToInt64(); var p = PointToClient(new Point((short)(l & 0xffff), (short)((l >> 16) & 0xffff))); if (p.Y < 44 * k && Qual(p) < 0) m.Result = (IntPtr)2; }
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
    static GraphicsPath Forma(RectangleF r, float raio) { var p = new GraphicsPath(); float d = raio * 2; p.AddArc(r.X, r.Y, d, d, 180, 90); p.AddArc(r.Right - d, r.Y, d, d, 270, 90); p.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90); p.AddArc(r.X, r.Bottom - d, d, d, 90, 90); p.CloseFigure(); return p; }
    static void Cheio(Graphics g, RectangleF r, float raio, Color c) { using (var p = Forma(r, raio)) using (var b = new SolidBrush(c)) g.FillPath(b, p); }
    void Vidro(Graphics g, Rectangle r) { using (var p = Forma(r, 14)) using (var b = new SolidBrush(Color.FromArgb(150, 12, 13, 19))) using (var c = new Pen(Color.FromArgb(38, 255, 255, 255))) { g.FillPath(vidro, p); g.FillPath(b, p); g.DrawPath(c, p); } }
    static void T(Graphics g, string t, Font f, Color c, float x, float y) { using (var b = new SolidBrush(c)) g.DrawString(t, f, b, x, y, StringFormat.GenericTypographic); }
    static void Meio(Graphics g, string t, Font f, Color c, Rectangle r) { using (var b = new SolidBrush(c)) using (var s = new StringFormat(StringFormat.GenericTypographic) { Alignment = StringAlignment.Center, LineAlignment = StringAlignment.Center }) g.DrawString(t, f, b, r, s); }
    void Botao(Graphics g, int i, string t, bool aceso) { bool v = sobre == i; Cheio(g, R(i), 9, aceso ? Color.FromArgb(v ? 255 : 236, Claro) : Color.FromArgb(v ? 60 : 34, 255, 255, 255)); Meio(g, t, forte, aceso ? Tinta : Branco, R(i)); }
    protected override void OnPaint(PaintEventArgs e) {
        var g = e.Graphics; g.ScaleTransform(k, k); g.InterpolationMode = InterpolationMode.HighQualityBicubic; g.DrawImage(fundo, 0, 0, 1000, 580); g.SmoothingMode = SmoothingMode.AntiAlias; g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
        T(g, "Eldravar", forte, Branco, 24, 14); T(g, "Reinos de Dragões", normal, Cinza, 92, 15);
        foreach (var i in new[] { Mini, Fechar }) { if (sobre == i) Cheio(g, R(i), 7, i == Fechar ? Color.FromArgb(200, 196, 52, 60) : Color.FromArgb(50, 255, 255, 255)); Meio(g, i == Mini ? "\uE921" : "\uE8BB", pequeno, Branco, R(i)); }
        if (!instala) {
            Vidro(g, new Rectangle(16, 64, 56, 200)); for (int i = 0; i < 4; i++) { if (pagina == i || sobre == i) Cheio(g, R(i), 10, Color.FromArgb(pagina == i ? 54 : 26, 255, 255, 255)); Meio(g, i == 0 ? "\uE80F" : i == 1 ? "\uE706" : i == 2 ? "\uE8B7" : "\uE81C", icone, pagina == i ? Color.White : Cinza, R(i)); }
        }
        if (pagina == 0) {
            Vidro(g, novidades); T(g, "Em Eldravar", titulo, Branco, novidades.X + 18, novidades.Y + 12);
            for (int i = 0; i < 3; i++) {
                var r = R(40 + i); using (var p = Forma(r, 10)) { var s = g.Save(); g.SetClip(p, CombineMode.Intersect); g.DrawImage(fotos[i], r.X, r.Y, 190, 95); using (var b = new SolidBrush(Color.FromArgb(235, 19, 20, 28))) g.FillRectangle(b, r.X, r.Y + 84, 190, 66); g.Restore(s); using (var c = new Pen(Color.FromArgb(sobre == 40 + i ? 130 : 32, 255, 255, 255))) g.DrawPath(c, p); }
                T(g, Cards[i, 0], forte, Branco, r.X + 12, r.Y + 90); T(g, i == 2 && instala ? "Luz e água bonitas,\nliga pelo launcher." : Cards[i, 1], miudo, Cinza, r.X + 12, r.Y + 111);
            }
        } else if (pagina == 3) Atualizacoes(g);
        else {
            Vidro(g, painel); T(g, Dicas[pagina], grande, Branco, painel.X + 24, painel.Y + 18);
            for (int i = 0; i < (pagina == 1 ? 2 : 4); i++) {
                var r = R(pagina == 1 ? Sh + i : Pa + i); int a = pagina == 1 ? 76 : 62, y = r.Y + r.Height / 2 - a / 2; Cheio(g, new Rectangle(painel.X + 14, y, painel.Width - 28, a), 11, Color.FromArgb(20, 255, 255, 255));
                T(g, pagina == 1 ? Pacote.Shaders[i][0] : Pastas[i, 0], titulo, Branco, painel.X + 32, r.Y + r.Height / 2 - 24); T(g, pagina == 1 ? Pacote.Shaders[i][2] : Pastas[i, 2], normal, Cinza, painel.X + 32, r.Y + r.Height / 2 + 3);
                if (pagina == 2) { Botao(g, Pa + i, "Abrir pasta", false); continue; }
                if (i == 0) { var q = new Rectangle(painel.X + 104, r.Y - 5, 96, 20); Cheio(g, q, 10, Color.FromArgb(46, 242, 200, 120)); Meio(g, "Recomendado", miudo, Color.FromArgb(246, 212, 146), q); }
                bool on = shader == Pacote.Shaders[i][0]; Botao(g, Sh + i, on ? sobre == Sh + i ? "Desligar" : "Ligado" : tem[i] ? "Ligar" : "Instalar", !on);
            }
            T(g, pagina == 1 ? "Tem outro shader? Arraste o arquivo .zip para esta janela." : "Também dá para arrastar um mod, textura ou shader para esta janela.", normal, Cinza, painel.X + 24, painel.Bottom - 38);
            if (pagina == 1) T(g, "O shader deixa o jogo mais bonito e usa a placa de vídeo. Se pesar, é só desligar aqui.", normal, Cinza, painel.X + 24, painel.Y + 262);
        }
        Vidro(g, caixa); T(g, "Eldravar", grande, Branco, caixa.X + 18, caixa.Y + 12); using (var b = new SolidBrush(luz)) g.FillEllipse(b, caixa.X + 19, caixa.Y + 54, 8, 8); T(g, servidor, normal, Branco, caixa.X + 33, caixa.Y + 48);
        using (var b = new SolidBrush(Cinza)) using (var s = new StringFormat(StringFormat.GenericTypographic) { Trimming = StringTrimming.EllipsisCharacter }) g.DrawString(texto, miudo, b, new RectangleF(caixa.X + 18, caixa.Y + 71, 204, 36), s);
        var j = R(Jogo); if (!ocupado) { Cheio(g, j, 10, sobre == Jogo ? Color.White : Claro); Meio(g, instala ? "Instalar" : "Jogar", titulo, Tinta, j); return; }
        Cheio(g, j, 10, Color.FromArgb(40, 255, 255, 255)); if (parte > 0.05) Cheio(g, new RectangleF(j.X, j.Y, (float)(j.Width * Math.Min(1, parte)), j.Height), 10, Color.FromArgb(70, 255, 255, 255)); Meio(g, parte > 0 ? "Preparando " + (int)(parte * 100) + "%" : "Um instante...", forte, Branco, j);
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
                if (Pacote.LerNovidades("lixo\n~|3/4|A|b\n+|hoje|C|d\n?|x|y|z").Count != 2 || Pacote.Andamento("3/4") != 0.75 || Pacote.Andamento("9/0") != 0 || Pacote.Andamento("9/3") != 1 || Pacote.Novidades(false).Count == 0) throw new Exception("novidades lidas errado");
                Pacote.Instalar(a[1], (t, p) => { }); Pacote.Perfil(a[1]);
                if (Pacote.Endereco != "") { // lista de servidores: troca só o endereço velho de Eldravar
                    var sv = Path.Combine(a[1], "eldravar", "servers.dat"); var certo = File.ReadAllBytes(sv); var velho = Pacote.TrocarEndereco(certo, "antigo.exemplo:25565");
                    if (velho == null || velho.SequenceEqual(certo) || Pacote.TrocarEndereco(velho, "antigo.exemplo:25565") != null || Pacote.TrocarEndereco(velho.Take(40).ToArray(), "x:1") != null) throw new Exception("leitura da lista de servidores");
                    File.WriteAllBytes(sv, velho); Pacote.Instalar(a[1], (t, p) => { }); if (!File.ReadAllBytes(sv).SequenceEqual(certo)) throw new Exception("lista de servidores não corrigida");
                }
                var op = Path.Combine(a[1], "eldravar", "options.txt"); var reg = Path.Combine(a[1], "eldravar", "instalados.txt"); var ultimo = File.ReadAllLines(reg).Last(x => x.StartsWith("resourcepacks/")); // atualização: liga o pacote novo e respeita o desligado
                File.WriteAllText(op, "fov:0.5\nresourcePacks:[\"vanilla\"]\n"); File.WriteAllLines(reg, File.ReadAllLines(reg).Where(x => x != ultimo)); Pacote.Instalar(a[1], (t, p) => { });
                if (File.ReadAllText(op).Replace("\r", "") != "fov:0.5\nresourcePacks:[\"vanilla\",\"file/" + ultimo.Substring(14) + "\"]\n") throw new Exception("pacote novo não ligou direito");
                var ini = Path.Combine(Pacote.Pasta(a[1], "config"), "iris.properties"); File.WriteAllText(ini, "maxShadowRenderDistance=8\nenableShaders=false\nshaderPack=\n"); if (Pacote.TemShader(a[1], 0) || Pacote.ShaderAtual(a[1]) != "") throw new Exception("shader entrou sem pedir");
                Pacote.LigarShader(a[1], 0, (t, p) => { }); if (!Pacote.TemShader(a[1], 0) || Pacote.ShaderAtual(a[1]) != "MakeUp" || !File.ReadAllText(ini).Contains("maxShadowRenderDistance=8")) throw new Exception("shader não ligou");
                Pacote.LigarShader(a[1], -1, null); if (Pacote.ShaderAtual(a[1]) != "") throw new Exception("shader não desligou");
                bool lixo = true; try { Pacote.Guardar(a[1], log + ".zip"); } catch (Aviso) { lixo = false; } if (lixo) throw new Exception("arquivo ruim aceito");
                foreach (var z in Directory.GetFiles(Pacote.Pasta(a[1], "shaderpacks"))) { var c = Path.Combine(a[1], "Meu.zip"); File.Copy(z, c, true); Pacote.Guardar(a[1], c); if (!File.Exists(Path.Combine(Pacote.Pasta(a[1], "shaderpacks"), "Meu.zip"))) throw new Exception("arraste não copiou"); }
                File.WriteAllText(log, "OK"); return 0; } catch (Exception e) { File.WriteAllText(log, e.ToString()); return 1; }
        }
        SetProcessDPIAware(); Application.EnableVisualStyles();
        if (a.Length == 3 && a[0] == "--foto") { using (var j = new Janela(mc, a[2] == "instalar")) using (var b = new Bitmap(j.ClientSize.Width, j.ClientSize.Height)) { j.CreateControl(); j.Exemplo(a[2] == "shaders" ? 1 : a[2] == "pastas" ? 2 : a[2] == "atualizacoes" ? 3 : 0); j.DrawToBitmap(b, new Rectangle(Point.Empty, b.Size)); b.Save(a[1]); } return 0; }
        if (a.Contains("--desinstalar")) { Instalador.Desinstalar(mc); return 0; }
        if (a.Contains("--atualizar")) { try { Process.Start(Instalador.Instalar(Application.ExecutablePath, false)); return 0; } catch (Exception e) { MessageBox.Show("Não consegui atualizar: " + e.Message, "Eldravar"); return 1; } }
        bool novo; using (new Mutex(true, Instalador.Instalado ? "EldravarLauncher" : "EldravarInstalador", out novo)) { if (novo) Application.Run(new Janela(mc, !Instalador.Instalado)); } return 0;
    }
}
