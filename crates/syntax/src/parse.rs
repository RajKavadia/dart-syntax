use crate::lex::{tokenize, Kw, Tok, Token};
use crate::{Diagnostic, Node, ParseOutput};

pub fn parse(source: &str) -> ParseOutput {
    let tokens = tokenize(source);
    let mut parser = Parser {
        source,
        tokens: &tokens,
        index: 0,
        diagnostics: Vec::new(),
    };
    let tree = parser.parse_unit();
    let diagnostics = parser.diagnostics;
    ParseOutput {
        ok: diagnostics.is_empty(),
        tree,
        diagnostics,
    }
}

struct Parser<'a> {
    source: &'a str,
    tokens: &'a [Token],
    index: usize,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Parser<'a> {
    fn parse_unit(&mut self) -> Node {
        let mut children = Vec::new();
        while self.at_directive() {
            children.push(self.parse_directive());
        }
        while !self.is_eof() {
            let before = self.index;
            children.push(self.parse_declaration());
            if self.index == before {
                self.error("expected a declaration");
                self.bump();
            }
        }
        self.node("CompilationUnit", 0, self.source.len() as u32, children)
    }

    fn at_directive(&self) -> bool {
        self.at_kw(Kw::Library)
            || self.at_kw(Kw::Import)
            || self.at_kw(Kw::Export)
            || self.at_kw(Kw::Part)
    }

    fn parse_directive(&mut self) -> Node {
        if self.at_kw(Kw::Library) {
            self.parse_library()
        } else if self.at_kw(Kw::Import) {
            self.parse_import_or_export("ImportDirective", true)
        } else if self.at_kw(Kw::Export) {
            self.parse_import_or_export("ExportDirective", false)
        } else {
            self.parse_part()
        }
    }

    fn parse_library(&mut self) -> Node {
        let start = self.peek().start;
        self.bump();
        let name = self.parse_dotted_name();
        let end = self.expect_semi(name.end);
        self.node("LibraryDirective", start, end, vec![name])
    }

    fn parse_import_or_export(&mut self, kind: &'static str, allow_as: bool) -> Node {
        let start = self.peek().start;
        self.bump();
        let mut children = vec![self.parse_string()];
        if allow_as && self.eat_kw(Kw::As) {
            children.push(self.parse_ident());
        }
        while self.at_kw(Kw::Show) || self.at_kw(Kw::Hide) {
            let combinator = if self.at_kw(Kw::Show) {
                "ShowCombinator"
            } else {
                "HideCombinator"
            };
            children.push(self.parse_combinator(combinator));
        }
        let end = self.expect_semi(children.last().map(|n| n.end).unwrap_or(start));
        self.node(kind, start, end, children)
    }

    fn parse_combinator(&mut self, kind: &'static str) -> Node {
        let start = self.peek().start;
        self.bump();
        let mut children = vec![self.parse_ident()];
        while self.eat(Tok::Comma) {
            if self.at_ident() {
                children.push(self.parse_ident());
            } else {
                break;
            }
        }
        let end = children.last().map(|n| n.end).unwrap_or(start);
        self.node(kind, start, end, children)
    }

    fn parse_part(&mut self) -> Node {
        let start = self.peek().start;
        self.bump();
        if self.eat_kw(Kw::Of) {
            let name = if self.at(Tok::String) {
                self.parse_string()
            } else {
                self.parse_dotted_name()
            };
            let end = self.expect_semi(name.end);
            self.node("PartOfDirective", start, end, vec![name])
        } else {
            let uri = self.parse_string();
            let end = self.expect_semi(uri.end);
            self.node("PartDirective", start, end, vec![uri])
        }
    }

    fn parse_dotted_name(&mut self) -> Node {
        let start_tok = self.expect_ident_token();
        let mut end = start_tok.end;
        while self.eat(Tok::Dot) {
            let part = self.expect_ident_token();
            end = part.end;
        }
        self.node("DottedName", start_tok.start, end, vec![])
    }

    fn parse_declaration(&mut self) -> Node {
        if self.at_kw(Kw::Class) {
            self.parse_class()
        } else if self.at_kw(Kw::Mixin) {
            self.parse_mixin()
        } else if self.at_kw(Kw::Enum) {
            self.parse_enum()
        } else if self.looks_like_function() {
            self.parse_function()
        } else if self.looks_like_variable() {
            let list = self.parse_variable_declaration_list();
            self.finish_variables("TopLevelVariableDeclaration", list)
        } else {
            self.error("expected a declaration");
            self.placeholder()
        }
    }

    fn parse_class(&mut self) -> Node {
        let start = self.peek().start;
        self.bump();
        let mut children = vec![self.parse_name_with_type_params()];
        if self.at_kw(Kw::Extends) {
            children.push(self.parse_type_clause(Kw::Extends, "ExtendsClause"));
        }
        if self.at_kw(Kw::With) {
            children.push(self.parse_type_clause(Kw::With, "WithClause"));
        }
        if self.at_kw(Kw::Implements) {
            children.push(self.parse_type_clause(Kw::Implements, "ImplementsClause"));
        }
        children.push(self.parse_braced_members("BlockClassBody"));
        let end = children.last().map(|n| n.end).unwrap_or(start);
        self.node("ClassDeclaration", start, end, children)
    }

    fn parse_mixin(&mut self) -> Node {
        let start = self.peek().start;
        self.bump();
        let _name = self.expect_ident_token();
        let mut children = Vec::new();
        if self.at_kw(Kw::On) {
            children.push(self.parse_type_clause(Kw::On, "MixinOnClause"));
        }
        children.push(self.parse_braced_members("BlockClassBody"));
        let end = children.last().map(|n| n.end).unwrap_or(start);
        self.node("MixinDeclaration", start, end, children)
    }

    fn parse_enum(&mut self) -> Node {
        let start = self.peek().start;
        self.bump();
        let name = self.parse_name_with_type_params();
        let body = self.parse_enum_body();
        let end = body.end;
        self.node("EnumDeclaration", start, end, vec![name, body])
    }

    fn parse_enum_body(&mut self) -> Node {
        let start = self.peek().start;
        if !self.eat(Tok::LBrace) {
            self.error("expected '{'");
            return self.placeholder();
        }
        let mut children = Vec::new();
        while !self.at(Tok::RBrace) && !self.is_eof() {
            if self.at_ident() {
                let name = self.peek();
                let text = self.slice(name.start, name.end);
                self.bump();
                children.push(self.leaf("EnumConstantDeclaration", name.start, name.end, text));
                if !self.eat(Tok::Comma) {
                    break;
                }
            } else {
                self.error("expected an enum constant");
                children.push(self.placeholder());
                break;
            }
        }
        let end = if self.at(Tok::RBrace) {
            let brace = self.bump();
            brace.end
        } else {
            self.error("expected '}'");
            children.last().map(|n| n.end).unwrap_or(start)
        };
        self.node("BlockEnumBody", start, end, children)
    }

    fn parse_name_with_type_params(&mut self) -> Node {
        let name = self.expect_ident_token();
        let mut end = name.end;
        let mut children = Vec::new();
        if self.at(Tok::Lt) {
            let params = self.parse_type_parameter_list();
            end = params.end;
            children.push(params);
        }
        self.node("NameWithTypeParameters", name.start, end, children)
    }

    fn parse_type_parameter_list(&mut self) -> Node {
        let start = self.peek().start;
        self.bump();
        let mut children = Vec::new();
        if !self.at(Tok::Gt) {
            loop {
                children.push(self.parse_type_parameter());
                if self.eat(Tok::Comma) && !self.at(Tok::Gt) {
                    continue;
                }
                break;
            }
        }
        let end = self.expect_gt(children.last().map(|n| n.end).unwrap_or(start));
        self.node("TypeParameterList", start, end, children)
    }

    fn parse_type_parameter(&mut self) -> Node {
        let name = self.expect_ident_token();
        let text = self.slice(name.start, name.end);
        let mut end = name.end;
        let mut children = Vec::new();
        if self.eat_kw(Kw::Extends) {
            let bound = self.parse_named_type();
            end = bound.end;
            children.push(bound);
        }
        self.leaf_children("TypeParameter", name.start, end, Some(text), children)
    }

    fn parse_type_clause(&mut self, keyword: Kw, kind: &'static str) -> Node {
        let start = self.peek().start;
        self.bump_kw(keyword);
        let mut children = vec![self.parse_named_type()];
        while self.eat(Tok::Comma) {
            children.push(self.parse_named_type());
        }
        let end = children.last().map(|n| n.end).unwrap_or(start);
        self.node(kind, start, end, children)
    }

    fn parse_braced_members(&mut self, kind: &'static str) -> Node {
        let start = self.peek().start;
        if !self.eat(Tok::LBrace) {
            self.error("expected '{'");
            return self.placeholder();
        }
        let mut children = Vec::new();
        while !self.at(Tok::RBrace) && !self.is_eof() {
            let before = self.index;
            children.push(self.parse_member());
            if self.index == before {
                self.error("expected a class member");
                children.push(self.placeholder());
            }
        }
        let end = if self.at(Tok::RBrace) {
            self.bump().end
        } else {
            self.error("expected '}'");
            children.last().map(|n| n.end).unwrap_or(start)
        };
        self.node(kind, start, end, children)
    }

    fn parse_member(&mut self) -> Node {
        if self.looks_like_method() {
            self.parse_method()
        } else if self.looks_like_variable() {
            let list = self.parse_variable_declaration_list();
            self.finish_variables("FieldDeclaration", list)
        } else {
            self.error("expected a class member");
            self.placeholder()
        }
    }

    fn parse_method(&mut self) -> Node {
        let start = self.peek().start;
        self.skip_modifiers();
        let mut children = Vec::new();
        if self.at_kw(Kw::Get) || self.at_kw(Kw::Set) {
            self.bump();
            let _name = self.expect_ident_token();
        } else if self.at_type_name() && self.next_is(Tok::LParen) {
            let _name = self.expect_ident_token();
        } else {
            children.push(self.parse_named_type());
            if self.at_kw(Kw::Get) || self.at_kw(Kw::Set) {
                self.bump();
            }
            let _name = self.expect_ident_token();
            if self.at(Tok::Lt) {
                children.push(self.parse_type_parameter_list());
            }
        }
        if self.at(Tok::LParen) {
            children.push(self.parse_parameter_list());
        }
        children.push(self.parse_function_body());
        let end = children.last().map(|n| n.end).unwrap_or(start);
        self.node("MethodDeclaration", start, end, children)
    }

    fn parse_function(&mut self) -> Node {
        let start = self.peek().start;
        self.skip_modifiers();
        let ty = self.parse_named_type();
        let _name = self.expect_ident_token();
        let mut expr_children = Vec::new();
        if self.at(Tok::Lt) {
            expr_children.push(self.parse_type_parameter_list());
        }
        let params = self.parse_parameter_list();
        let body = self.parse_function_body();
        let expr_start = params.start;
        let expr_end = body.end;
        expr_children.push(params);
        expr_children.push(body);
        let expr = self.node("FunctionExpression", expr_start, expr_end, expr_children);
        self.node("FunctionDeclaration", start, expr.end, vec![ty, expr])
    }

    fn parse_parameter_list(&mut self) -> Node {
        let start = self.peek().start;
        if !self.eat(Tok::LParen) {
            self.error("expected '('");
            return self.placeholder();
        }
        let mut children = Vec::new();
        while !self.at(Tok::RParen)
            && !self.is_eof()
            && !self.at(Tok::LBrace)
            && !self.at(Tok::RBrace)
        {
            children.push(self.parse_parameter());
            if !self.eat(Tok::Comma) {
                break;
            }
        }
        let end = if self.at(Tok::RParen) {
            self.bump().end
        } else {
            self.error("expected ')'");
            let marker = self.marker();
            children.push(marker);
            children.last().map(|node| node.end).unwrap_or(start + 1)
        };
        self.node("FormalParameterList", start, end, children)
    }

    fn parse_parameter(&mut self) -> Node {
        if self.looks_like_type_before_name() {
            let ty = self.parse_named_type();
            let name = self.expect_ident_token();
            self.node("RegularFormalParameter", ty.start, name.end, vec![ty])
        } else {
            let name = self.expect_ident_token();
            self.node("RegularFormalParameter", name.start, name.end, vec![])
        }
    }

    fn parse_function_body(&mut self) -> Node {
        if self.at(Tok::Semicolon) {
            let semi = self.bump();
            return self.node("EmptyFunctionBody", semi.start, semi.end, vec![]);
        }
        if self.at(Tok::Arrow) {
            let start = self.peek().start;
            self.bump();
            let expr = self.parse_expression();
            let end = self.expect_semi(expr.end);
            return self.node("ExpressionFunctionBody", start, end, vec![expr]);
        }
        let async_start = if self.at_async() {
            let start = self.peek().start;
            self.bump();
            if self.at(Tok::Star) {
                self.bump();
            }
            Some(start)
        } else {
            None
        };
        let block = self.parse_block();
        if let Some(start) = async_start {
            self.node("BlockFunctionBody", start, block.end, vec![block])
        } else {
            self.node("BlockFunctionBody", block.start, block.end, vec![block])
        }
    }

    fn parse_block(&mut self) -> Node {
        let start = self.peek().start;
        if !self.eat(Tok::LBrace) {
            self.error("expected '{'");
            return self.placeholder();
        }
        let mut children = Vec::new();
        while !self.at(Tok::RBrace) && !self.is_eof() {
            let before = self.index;
            children.push(self.parse_statement());
            if self.index == before {
                self.error("expected a statement");
                children.push(self.placeholder());
            }
        }
        let end = if self.at(Tok::RBrace) {
            self.bump().end
        } else {
            self.error("expected '}'");
            children.last().map(|n| n.end).unwrap_or(start)
        };
        self.node("Block", start, end, children)
    }

    fn parse_statement(&mut self) -> Node {
        if self.at(Tok::LBrace) {
            self.parse_block()
        } else if self.at_kw(Kw::If) {
            self.parse_if()
        } else if self.at_kw(Kw::Return) {
            self.parse_return()
        } else if self.looks_like_variable() {
            let list = self.parse_variable_declaration_list();
            self.finish_variables("VariableDeclarationStatement", list)
        } else {
            let expr = self.parse_expression();
            let end = self.expect_semi(expr.end);
            self.node("ExpressionStatement", expr.start, end, vec![expr])
        }
    }

    fn parse_if(&mut self) -> Node {
        let start = self.peek().start;
        self.bump();
        if !self.eat(Tok::LParen) {
            self.error("expected '('");
        }
        let condition = self.parse_expression();
        if !self.eat(Tok::RParen) {
            self.error("expected ')'");
        }
        let then_stmt = self.parse_statement();
        let mut end = then_stmt.end;
        let mut children = vec![condition, then_stmt];
        if self.eat_kw(Kw::Else) {
            let else_stmt = self.parse_statement();
            end = else_stmt.end;
            children.push(else_stmt);
        }
        self.node("IfStatement", start, end, children)
    }

    fn parse_return(&mut self) -> Node {
        let start = self.peek().start;
        self.bump();
        let mut children = Vec::new();
        if !self.at(Tok::Semicolon) && !self.at(Tok::RBrace) && !self.is_eof() {
            children.push(self.parse_expression());
        }
        let fallback = children.last().map(|n| n.end).unwrap_or(start);
        let end = self.expect_semi(fallback);
        self.node("ReturnStatement", start, end, children)
    }

    fn parse_variable_declaration_list(&mut self) -> Node {
        let start = self.peek().start;
        let mut saw_var = false;
        loop {
            if self.at_kw(Kw::Late)
                || self.at_kw(Kw::Final)
                || self.at_kw(Kw::Const)
                || self.at_kw(Kw::Static)
                || self.at_kw(Kw::External)
                || self.at_kw(Kw::Abstract)
                || self.at_kw(Kw::Covariant)
            {
                self.bump();
                continue;
            }
            if self.at_kw(Kw::Var) {
                saw_var = true;
                self.bump();
                continue;
            }
            break;
        }
        let mut children = Vec::new();
        if !saw_var && self.looks_like_type_before_name() {
            children.push(self.parse_named_type());
        }
        loop {
            children.push(self.parse_variable());
            if self.eat(Tok::Comma) && !self.at(Tok::Semicolon) {
                continue;
            }
            break;
        }
        let end = children.last().map(|n| n.end).unwrap_or(self.peek().start);
        self.node("VariableDeclarationList", start, end, children)
    }

    fn parse_variable(&mut self) -> Node {
        let name = self.expect_ident_token();
        let mut end = name.end;
        let mut children = Vec::new();
        if self.eat(Tok::Eq) {
            let expr = self.parse_expression();
            end = expr.end;
            children.push(expr);
        }
        self.node("VariableDeclaration", name.start, end, children)
    }

    fn finish_variables(&mut self, kind: &'static str, list: Node) -> Node {
        let start = list.start;
        let end = self.expect_semi(list.end);
        self.node(kind, start, end, vec![list])
    }

    fn parse_expression(&mut self) -> Node {
        self.parse_binary(0)
    }

    fn parse_binary(&mut self, min_prec: u8) -> Node {
        let mut left = self.parse_unary();
        while let Some(prec) = self.infix_prec() {
            if prec < min_prec {
                break;
            }
            self.bump();
            let right = self.parse_binary(prec + 1);
            let start = left.start;
            let end = right.end;
            left = self.node("BinaryExpression", start, end, vec![left, right]);
        }
        left
    }

    fn infix_prec(&self) -> Option<u8> {
        Some(match self.peek().kind {
            Tok::PipePipe => 1,
            Tok::AmpAmp => 2,
            Tok::EqEq | Tok::BangEq | Tok::Lt | Tok::Gt | Tok::LtEq | Tok::GtEq => 3,
            Tok::Plus | Tok::Minus => 4,
            Tok::Star | Tok::Slash | Tok::Percent => 5,
            _ => return None,
        })
    }

    fn parse_unary(&mut self) -> Node {
        if self.at_await() {
            let start = self.peek().start;
            self.bump();
            let expr = self.parse_unary();
            let end = expr.end;
            return self.node("AwaitExpression", start, end, vec![expr]);
        }
        if self.at(Tok::Bang) || self.at(Tok::Minus) || self.at(Tok::Plus) {
            let start = self.peek().start;
            self.bump();
            let expr = self.parse_unary();
            let end = expr.end;
            return self.node("PrefixExpression", start, end, vec![expr]);
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Node {
        let mut expr = self.parse_primary();
        loop {
            if self.at(Tok::LParen) {
                let args = self.parse_argument_list();
                let start = expr.start;
                let end = args.end;
                expr = self.node("MethodInvocation", start, end, vec![expr, args]);
            } else if self.at(Tok::Dot) {
                self.bump();
                let name = self.parse_ident();
                if self.at(Tok::LParen) {
                    let args = self.parse_argument_list();
                    let start = expr.start;
                    let end = args.end;
                    expr = self.node("MethodInvocation", start, end, vec![expr, name, args]);
                } else if expr.kind == "SimpleIdentifier" {
                    let start = expr.start;
                    let end = name.end;
                    expr = self.node("PrefixedIdentifier", start, end, vec![expr, name]);
                } else {
                    let start = expr.start;
                    let end = name.end;
                    expr = self.node("PropertyAccess", start, end, vec![expr, name]);
                }
            } else {
                break;
            }
        }
        expr
    }

    fn parse_argument_list(&mut self) -> Node {
        let start = self.peek().start;
        self.bump();
        let mut children = Vec::new();
        if !self.at(Tok::RParen) {
            loop {
                children.push(self.parse_expression());
                if self.eat(Tok::Comma) && !self.at(Tok::RParen) {
                    continue;
                }
                break;
            }
        }
        let end = if self.at(Tok::RParen) {
            self.bump().end
        } else {
            self.error("expected ')'");
            children.last().map(|n| n.end).unwrap_or(start)
        };
        self.node("ArgumentList", start, end, children)
    }

    fn parse_primary(&mut self) -> Node {
        let token = self.peek();
        match token.kind {
            Tok::Int => {
                self.bump();
                let text = self.slice(token.start, token.end);
                self.leaf("IntegerLiteral", token.start, token.end, text)
            }
            Tok::Double => {
                self.bump();
                let text = self.slice(token.start, token.end);
                self.leaf("DoubleLiteral", token.start, token.end, text)
            }
            Tok::String => self.parse_string(),
            Tok::Keyword(Kw::True) | Tok::Keyword(Kw::False) => {
                self.bump();
                let text = self.slice(token.start, token.end);
                self.leaf("BooleanLiteral", token.start, token.end, text)
            }
            Tok::Keyword(Kw::Null) => {
                self.bump();
                let text = self.slice(token.start, token.end);
                self.leaf("NullLiteral", token.start, token.end, text)
            }
            Tok::Ident => self.parse_ident(),
            Tok::LParen => {
                let start = token.start;
                self.bump();
                let expr = self.parse_expression();
                let end = if self.at(Tok::RParen) {
                    self.bump().end
                } else {
                    self.error("expected ')'");
                    expr.end
                };
                self.node("ParenthesizedExpression", start, end, vec![expr])
            }
            _ => {
                self.error("expected an expression");
                self.placeholder()
            }
        }
    }

    fn parse_named_type(&mut self) -> Node {
        let token = self.peek();
        if !self.at_type_name() {
            self.error("expected a type name");
            return self.placeholder();
        }
        let start = token.start;
        let mut end = token.end;
        self.bump();
        while self.eat(Tok::Dot) {
            let part = self.expect_ident_token();
            end = part.end;
        }
        let mut children = Vec::new();
        if self.at(Tok::Lt) {
            let args = self.parse_type_argument_list();
            end = args.end;
            children.push(args);
        }
        if self.at(Tok::Question) {
            end = self.bump().end;
        }
        self.node("NamedType", start, end, children)
    }

    fn parse_type_argument_list(&mut self) -> Node {
        let start = self.peek().start;
        self.bump();
        let mut children = vec![self.parse_named_type()];
        while self.eat(Tok::Comma) && !self.at(Tok::Gt) {
            children.push(self.parse_named_type());
        }
        let end = self.expect_gt(children.last().map(|n| n.end).unwrap_or(start));
        self.node("TypeArgumentList", start, end, children)
    }

    fn parse_string(&mut self) -> Node {
        let token = self.peek();
        if token.kind != Tok::String {
            self.error("expected a string literal");
            return self.placeholder();
        }
        self.bump();
        let text = self.slice(token.start, token.end);
        self.leaf("SimpleStringLiteral", token.start, token.end, text)
    }

    fn parse_ident(&mut self) -> Node {
        let token = self.expect_ident_token();
        let text = self.slice(token.start, token.end);
        self.leaf("SimpleIdentifier", token.start, token.end, text)
    }

    fn looks_like_function(&self) -> bool {
        let i = self.skip_modifiers_from(self.index);
        if self.token_at(i).kind == Tok::Keyword(Kw::Get)
            || self.token_at(i).kind == Tok::Keyword(Kw::Set)
        {
            return false;
        }
        if self.is_type_name_at(i) && self.token_at(i + 1).kind == Tok::LParen {
            return false;
        }
        if let Some(after) = self.skip_type_from(i) {
            let name = self.token_at(after);
            if name.kind == Tok::Ident && self.token_at(after + 1).kind == Tok::LParen {
                return true;
            }
            if name.kind == Tok::Ident && self.token_at(after + 1).kind == Tok::Lt {
                return self.has_paren_after_angles(after + 1);
            }
        }
        false
    }

    fn looks_like_method(&self) -> bool {
        let i = self.skip_modifiers_from(self.index);
        if self.saw_var(self.index, i) {
            return false;
        }
        if matches!(
            self.token_at(i).kind,
            Tok::Keyword(Kw::Get) | Tok::Keyword(Kw::Set)
        ) {
            return true;
        }
        if self.is_type_name_at(i) && self.token_at(i + 1).kind == Tok::LParen {
            return true;
        }
        if let Some(after) = self.skip_type_from(i) {
            let name = self.token_at(after);
            if matches!(name.kind, Tok::Keyword(Kw::Get) | Tok::Keyword(Kw::Set)) {
                return true;
            }
            if name.kind == Tok::Ident {
                let next = self.token_at(after + 1).kind;
                if next == Tok::LParen || next == Tok::Lt {
                    return true;
                }
            }
        }
        false
    }

    fn looks_like_variable(&self) -> bool {
        let i = self.skip_modifiers_from(self.index);
        if i != self.index {
            return true;
        }
        self.looks_like_type_before_name()
    }

    fn looks_like_type_before_name(&self) -> bool {
        let Some(after) = self.skip_type_from(self.index) else {
            return false;
        };
        if after == self.index {
            return false;
        }
        self.token_at(after).kind == Tok::Ident
    }

    fn saw_var(&self, from: usize, to: usize) -> bool {
        self.tokens[from..to]
            .iter()
            .any(|token| token.kind == Tok::Keyword(Kw::Var))
    }

    fn has_paren_after_angles(&self, lt: usize) -> bool {
        let Some(after) = self.skip_angles_from(lt) else {
            return false;
        };
        self.token_at(after).kind == Tok::LParen
    }

    fn skip_modifiers(&mut self) {
        self.index = self.skip_modifiers_from(self.index);
    }

    fn skip_modifiers_from(&self, mut i: usize) -> usize {
        while matches!(
            self.token_at(i).kind,
            Tok::Keyword(
                Kw::Late
                    | Kw::Final
                    | Kw::Const
                    | Kw::Static
                    | Kw::External
                    | Kw::Abstract
                    | Kw::Covariant
                    | Kw::Var
            )
        ) {
            i += 1;
        }
        i
    }

    fn skip_type_from(&self, i: usize) -> Option<usize> {
        if !self.is_type_name_at(i) {
            return None;
        }
        let mut i = i + 1;
        while self.token_at(i).kind == Tok::Dot && self.token_at(i + 1).kind == Tok::Ident {
            i += 2;
        }
        if self.token_at(i).kind == Tok::Lt {
            i = self.skip_angles_from(i)?;
        }
        if self.token_at(i).kind == Tok::Question {
            i += 1;
        }
        Some(i)
    }

    fn skip_angles_from(&self, i: usize) -> Option<usize> {
        if self.token_at(i).kind != Tok::Lt {
            return None;
        }
        let mut depth = 0usize;
        let mut i = i;
        while self.token_at(i).kind != Tok::Eof {
            match self.token_at(i).kind {
                Tok::Lt => depth += 1,
                Tok::Gt => {
                    depth -= 1;
                    i += 1;
                    if depth == 0 {
                        return Some(i);
                    }
                    continue;
                }
                _ => {}
            }
            i += 1;
        }
        None
    }

    fn at_async(&self) -> bool {
        self.at_ident_text("async")
            && (self.next_is(Tok::LBrace) || self.next_is(Tok::Arrow) || self.next_is(Tok::Star))
    }

    fn at_await(&self) -> bool {
        self.at_ident_text("await")
    }

    fn at_ident_text(&self, text: &str) -> bool {
        let token = self.peek();
        token.kind == Tok::Ident && self.slice(token.start, token.end) == text
    }

    fn at_type_name(&self) -> bool {
        self.at_ident() || self.at_kw(Kw::Void) || self.at_kw(Kw::Dynamic)
    }

    fn is_type_name_at(&self, i: usize) -> bool {
        matches!(
            self.token_at(i).kind,
            Tok::Ident | Tok::Keyword(Kw::Void) | Tok::Keyword(Kw::Dynamic)
        )
    }

    fn at_ident(&self) -> bool {
        self.at(Tok::Ident)
    }

    fn expect_ident_token(&mut self) -> Token {
        let token = self.peek();
        if token.kind == Tok::Ident {
            self.bump()
        } else if let Tok::Keyword(kw) = token.kind {
            if matches!(
                kw,
                Kw::Of | Kw::On | Kw::Show | Kw::Hide | Kw::Get | Kw::Set
            ) {
                self.bump()
            } else {
                self.error("expected an identifier");
                self.placeholder_token()
            }
        } else {
            self.error("expected an identifier");
            self.placeholder_token()
        }
    }

    fn expect_semi(&mut self, fallback: u32) -> u32 {
        if self.at(Tok::Semicolon) {
            self.bump().end
        } else {
            self.error("expected ';'");
            fallback
        }
    }

    fn expect_gt(&mut self, fallback: u32) -> u32 {
        if self.at(Tok::Gt) {
            self.bump().end
        } else {
            self.error("expected '>'");
            fallback
        }
    }

    fn placeholder(&mut self) -> Node {
        let token = self.peek();
        let node = self.node("Placeholder", token.start, token.end, vec![]);
        if token.kind != Tok::Eof
            && token.kind != Tok::RBrace
            && token.kind != Tok::LBrace
            && token.kind != Tok::Semicolon
        {
            self.bump();
        }
        node
    }

    fn marker(&self) -> Node {
        let token = self.peek();
        self.node("Placeholder", token.start, token.end, vec![])
    }

    fn placeholder_token(&mut self) -> Token {
        let token = self.peek();
        if token.kind != Tok::Eof {
            self.bump();
        }
        token
    }

    fn error(&mut self, message: &str) {
        let token = self.peek();
        self.diagnostics.push(Diagnostic {
            message: message.to_string(),
            start: token.start,
            end: token.end,
        });
    }

    fn node(&self, kind: &'static str, start: u32, end: u32, children: Vec<Node>) -> Node {
        Node {
            kind,
            start,
            end,
            text: None,
            children,
        }
    }

    fn leaf(&self, kind: &'static str, start: u32, end: u32, text: String) -> Node {
        self.leaf_children(kind, start, end, Some(text), vec![])
    }

    fn leaf_children(
        &self,
        kind: &'static str,
        start: u32,
        end: u32,
        text: Option<String>,
        children: Vec<Node>,
    ) -> Node {
        Node {
            kind,
            start,
            end,
            text,
            children,
        }
    }

    fn slice(&self, start: u32, end: u32) -> String {
        self.source[start as usize..end as usize].to_string()
    }

    fn peek(&self) -> Token {
        self.tokens[self.index.min(self.tokens.len() - 1)]
    }

    fn token_at(&self, index: usize) -> Token {
        self.tokens[index.min(self.tokens.len() - 1)]
    }

    fn bump(&mut self) -> Token {
        let token = self.peek();
        if token.kind != Tok::Eof {
            self.index += 1;
        }
        token
    }

    fn eat(&mut self, kind: Tok) -> bool {
        if self.at(kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn eat_kw(&mut self, kw: Kw) -> bool {
        if self.at_kw(kw) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn bump_kw(&mut self, kw: Kw) {
        if !self.eat_kw(kw) {
            self.error("expected a keyword");
        }
    }

    fn at(&self, kind: Tok) -> bool {
        self.peek().kind == kind
    }

    fn next_is(&self, kind: Tok) -> bool {
        self.token_at(self.index + 1).kind == kind
    }

    fn at_kw(&self, kw: Kw) -> bool {
        self.peek().kind == Tok::Keyword(kw)
    }

    fn is_eof(&self) -> bool {
        self.peek().kind == Tok::Eof
    }
}
