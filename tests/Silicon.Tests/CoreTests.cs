using Xunit;

namespace Silicon.Tests;

public sealed class CoreTests
{
    [Fact]
    public void Vdf_ParseAndSerialize_RoundTripsEscapedValues()
    {
        const string input = """
            "UserLocalConfigStore"
            {
                // comentário ignorado
                "Software"
                {
                    "Valve"
                    {
                        "LaunchOptions" "-novid -freq 144 \"test\""
                    }
                }
            }
            """;

        var root = Vdf.Parse(input);
        var valve = root.Child("userlocalconfigstore")?.Child("SOFTWARE")?.Child("valve");
        Assert.NotNull(valve);
        Assert.Equal("-novid -freq 144 \"test\"", valve.Get("LaunchOptions"));

        valve.Set("launchoptions", "-high");
        Assert.Equal("-high", valve.Get("LaunchOptions"));

        var serialized = Vdf.Serialize(root);
        var reparsed = Vdf.Parse(serialized);
        Assert.Equal("-high", reparsed.Child("UserLocalConfigStore")?.Child("Software")?.Child("Valve")?.Get("LaunchOptions"));
    }

    [Fact]
    public void Vdf_GetOrAddChildAndRemove_RespectsCaseInsensitivity()
    {
        var root = new VdfNode();
        var child = root.GetOrAddChild("Apps");
        child.Set("Key", "Value");

        Assert.Same(child, root.GetOrAddChild("apps"));
        Assert.Equal("Value", child.Get("key"));

        child.Remove("KEY");
        Assert.Null(child.Get("Key"));
    }

    [Fact]
    public void InfoNode_DisplayAndIsGroup_BehaveAsExpected()
    {
        var root = new InfoNode { Header = "Sistema" };
        Assert.False(root.IsGroup);
        Assert.Equal("Sistema", root.Display);

        var child = root.Add("CPU", "Core i5");
        Assert.True(root.IsGroup);
        Assert.Equal("CPU: Core i5", child.Display);
    }

    [Fact]
    public void ReportBuilder_ToNode_FiltersSerialNumbersForPrivacy()
    {
        var root = new InfoNode { Header = "Placa-mãe" };
        root.Add("Modelo", "B460M");
        root.Add("Número de série", "SECRET-123");
        root.Add("Serial Number", "SECRET-456");

        var reportNode = ReportBuilder.ToNode(root);
        Assert.NotNull(reportNode);
        Assert.NotNull(reportNode.Children);
        Assert.Single(reportNode.Children);
        Assert.Equal("Modelo", reportNode.Children[0].Name);
        Assert.Equal("B460M", reportNode.Children[0].Value);
    }

    [Fact]
    public void ReportBuilder_Json_ContainsVersionAndMachine()
    {
        var data = new ReportData
        {
            Machine = "TEST-PC",
            AppVersion = "0.18.0",
        };

        var json = ReportBuilder.Json(data);
        Assert.Contains("TEST-PC", json);
        Assert.Contains("0.18.0", json);
    }
}
