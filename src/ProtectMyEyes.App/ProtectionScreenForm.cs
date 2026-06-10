using ProtectMyEyes.Core;

namespace ProtectMyEyes.App;

internal sealed class ProtectionScreenForm : Form
{
    private readonly EyeCareSettings settings;
    private readonly int earlyCloseCount;
    private readonly DateTimeOffset breakStartedAt;
    private readonly Label countdownLabel;
    private readonly System.Windows.Forms.Timer countdownTimer;
    private Image? backgroundImage;
    private int lastShownSeconds = -1;

    public bool CompletedNaturally { get; private set; }

    public ProtectionScreenForm(EyeCareSettings settings, int earlyCloseCount)
    {
        this.settings = settings;
        this.earlyCloseCount = earlyCloseCount;
        breakStartedAt = DateTimeOffset.Now;

        FormBorderStyle = FormBorderStyle.None;
        Icon = AppIcons.Main;
        StartPosition = FormStartPosition.Manual;
        Bounds = settings.ScreenScope == ProtectionScreenScope.AllScreens
            ? SystemInformation.VirtualScreen
            : Screen.PrimaryScreen?.Bounds ?? SystemInformation.VirtualScreen;
        BackColor = Color.Black;
        TopMost = true;
        ShowInTaskbar = false;
        KeyPreview = true;
        DoubleClick += (_, _) => CloseEarly();
        SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer, true);

        LoadBackgroundImage();

        var backgroundBox = new PictureBox
        {
            Dock = DockStyle.Fill,
            BackColor = Color.Black,
            Image = backgroundImage,
            SizeMode = PictureBoxSizeMode.StretchImage
        };
        backgroundBox.DoubleClick += (_, _) => CloseEarly();
        Controls.Add(backgroundBox);

        var overlay = new TableLayoutPanel
        {
            Dock = DockStyle.Fill,
            BackColor = Color.FromArgb(80, 0, 0, 0),
            ColumnCount = 1,
            RowCount = 3
        };
        overlay.RowStyles.Add(new RowStyle(SizeType.Percent, 45));
        overlay.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        overlay.RowStyles.Add(new RowStyle(SizeType.Percent, 55));
        overlay.DoubleClick += (_, _) => CloseEarly();

        var centerPanel = new TableLayoutPanel
        {
            AutoSize = false,
            Size = new Size(Math.Max(600, Bounds.Width - 160), 260),
            Anchor = AnchorStyles.None,
            BackColor = Color.Transparent,
            ColumnCount = 1,
            RowCount = 2
        };
        centerPanel.RowStyles.Add(new RowStyle(SizeType.Absolute, 130));
        centerPanel.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        centerPanel.DoubleClick += (_, _) => CloseEarly();

        countdownLabel = new Label
        {
            AutoSize = false,
            Dock = DockStyle.Fill,
            ForeColor = Color.White,
            Font = new Font(FontFamily.GenericSansSerif, 104F, FontStyle.Bold),
            TextAlign = ContentAlignment.MiddleCenter,
            BackColor = Color.Transparent
        };
        countdownLabel.DoubleClick += (_, _) => CloseEarly();

        var tipsLabel = new Label
        {
            AutoSize = false,
            Dock = DockStyle.Top,
            Height = 120,
            ForeColor = Color.White,
            Font = new Font("Microsoft YaHei", 34F, FontStyle.Regular),
            Text = settings.Tips,
            TextAlign = ContentAlignment.MiddleCenter,
            BackColor = Color.Transparent,
            Margin = new Padding(0, 24, 0, 0)
        };
        tipsLabel.DoubleClick += (_, _) => CloseEarly();

        centerPanel.Controls.Add(countdownLabel, 0, 0);
        centerPanel.Controls.Add(tipsLabel, 0, 1);
        overlay.Controls.Add(new Panel(), 0, 0);
        overlay.Controls.Add(centerPanel, 0, 1);
        overlay.Controls.Add(new Panel(), 0, 2);
        backgroundBox.Controls.Add(overlay);

        var hintLabel = new Label
        {
            AutoSize = true,
            ForeColor = Color.FromArgb(200, 255, 255, 255),
            Font = new Font("Microsoft YaHei", 18F, FontStyle.Regular),
            Text = BuildHintText(),
            BackColor = Color.Transparent,
            Anchor = AnchorStyles.Right | AnchorStyles.Bottom
        };
        hintLabel.DoubleClick += (_, _) => CloseEarly();
        backgroundBox.Controls.Add(hintLabel);
        hintLabel.Location = new Point(
            Math.Max(0, Bounds.Width - hintLabel.Width - 28),
            Math.Max(0, Bounds.Height - hintLabel.Height - 22));
        hintLabel.BringToFront();

        countdownTimer = new System.Windows.Forms.Timer
        {
            Interval = 1000
        };
        countdownTimer.Tick += (_, _) => RefreshCountdown();

        KeyDown += (_, e) =>
        {
            if (e.KeyCode == Keys.Escape)
            {
                CloseEarly();
            }
        };
    }

    protected override void OnShown(EventArgs e)
    {
        base.OnShown(e);
        RefreshCountdown();
        countdownTimer.Start();
    }

    protected override void OnFormClosed(FormClosedEventArgs e)
    {
        countdownTimer.Stop();
        countdownTimer.Dispose();
        backgroundImage?.Dispose();
        base.OnFormClosed(e);
    }

    private void RefreshCountdown()
    {
        var remaining = EyeCareSchedule.GetBreakRemaining(breakStartedAt, DateTimeOffset.Now, settings);
        if (remaining == TimeSpan.Zero)
        {
            CompletedNaturally = true;
            Close();
            return;
        }

        var seconds = (int)Math.Ceiling(remaining.TotalSeconds);
        if (seconds == lastShownSeconds)
        {
            return;
        }

        lastShownSeconds = seconds;
        countdownLabel.Text = seconds.ToString("0");
    }

    private void CloseEarly()
    {
        Close();
    }

    private string BuildHintText()
    {
        return earlyCloseCount > 0
            ? $"鼠标双击关闭{Environment.NewLine}上次没有休息满 20 秒，已提前关闭 {earlyCloseCount} 次"
            : "鼠标双击关闭";
    }

    private void LoadBackgroundImage()
    {
        var path = settings.BackgroundMediaPath;
        var kind = BackgroundMediaKindResolver.Resolve(path);
        if (kind == BackgroundMediaKind.None || path is null || !File.Exists(path))
        {
            return;
        }

        try
        {
            backgroundImage = Image.FromFile(path);
        }
        catch
        {
            backgroundImage = null;
        }
    }
}
