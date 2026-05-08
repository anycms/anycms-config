
publish:
    cargo publish --registry r404 -p anycms-config-macro
    cargo publish --registry r404 -p anycms-config

release-patch:
    cargo release patch --registry r404 --execute

release-minor:
    cargo release minor --registry r404 --execute

release-major:
    cargo release major --registry r404 --execute