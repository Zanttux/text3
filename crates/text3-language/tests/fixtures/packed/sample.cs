using System;
namespace Demo {
    /// <summary>Doc</summary>
    public sealed class Account<T> : IDisposable where T : class {
        private readonly Dictionary<string, int> _map = new();
        public int Id { get; init; }
        public async Task<int> RunAsync(string name, CancellationToken ct = default) {
            var s = $"hello {name} \u00e9";
            foreach (var (k, v) in _map) { if (v > 3 && k != null) Console.WriteLine(k + v); }
            return await Task.FromResult(name?.Length ?? 0);
        }
        public void Dispose() { /* nothing */ }
    }
}
