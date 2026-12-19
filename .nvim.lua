vim.lsp.config('rust_analyzer', {
    settings = {
        ['rust-analyzer'] = {
            cargo = {
                features = [ "client" ]
            }
        },
    }
})
vim.lsp.enable('rust_analyzer')
print("test")
